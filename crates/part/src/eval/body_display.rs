// SPDX-License-Identifier: GPL-2.0-only
//! What the window shows on a body in addition to its shape (#4424).
use super::evaluated::EvaluatedPart;
use crate::{
    feature::FeatureId,
    kernel::{DisplayDetail, DisplayTriangle, NamedFaceMesh},
};
use oblikovati_foundation::DomainError;

/// The linear colors of the lines of a cosmetic thread and of a mark.
pub(crate) const THREAD_COLOR: [f32; 4] = [0.2, 0.22, 0.26, 1.0];
pub(crate) const MARK_COLOR: [f32; 4] = [0.05, 0.05, 0.06, 1.0];

/// A mesh, and its linear color if it is not the color of the part.
type ColoredMesh = (NamedFaceMesh, Option<[f32; 4]>);

impl EvaluatedPart {
    /// The meshes of one body of [`Self::live_body_slots`], each with its linear color if it is
    /// not the color of the part. The lines of threads and marks are meshes without a key.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PrismMeshOptions};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let options = PrismMeshOptions { chord_error: 0.05, angular_error: 0.25 };
    /// for body in evaluated.live_body_slots() {
    ///     assert!(!evaluated.display_body(body, options).unwrap().is_empty());
    /// }
    /// ```
    pub fn display_body(
        &self,
        slot: (FeatureId, u32),
        detail: impl Into<DisplayDetail>,
    ) -> Result<Vec<ColoredMesh>, DomainError> {
        let body = self.body_at(slot)?;
        let colors = body.finish_face_colors();
        let faces = self.tessellate_body(slot, detail)?;
        let mut shown: Vec<_> = faces
            .into_iter()
            .map(|face| {
                let c = colors.and_then(|map| map.get(&face.key)).copied();
                (face, c)
            })
            .collect();
        append_body_overlays(body, &mut shown);
        Ok(shown)
    }
}

fn append_body_overlays(body: &crate::kernel::NamedSolid, shown: &mut Vec<ColoredMesh>) {
    for (lines, color) in [
        (body.thread_overlay_triangles(), THREAD_COLOR),
        (body.mark_overlay_triangles(), MARK_COLOR),
    ] {
        shown.extend((!lines.is_empty()).then(|| (overlay_mesh(&lines), Some(color))));
    }
}

fn overlay_mesh(lines: &[DisplayTriangle]) -> NamedFaceMesh {
    NamedFaceMesh {
        key: Vec::new(),
        triangles: lines.iter().map(|line| line.positions).collect(),
        // Without the normals of all lines, the renderer uses the normal of each triangle.
        normals: lines.iter().map_while(|line| line.normals).collect(),
    }
}
