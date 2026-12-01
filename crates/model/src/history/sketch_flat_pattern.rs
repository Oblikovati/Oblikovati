// SPDX-License-Identifier: GPL-2.0-only
//! Atomic history edits for 2D Sketch Project Flat Pattern.
use super::super::{DocumentSnapshot, RecipeReservations};
use super::create::create_projected_line;
use crate::{
    document_sketch::{DocumentSketchId, SketchProjectionSource},
    feature::FeatureId,
    sketch::SketchEntityId,
};

const MIN_SEGMENT_LEN_CM: f64 = 1e-6;

impl DocumentSnapshot {
    /// Project unfolded 2D boundary segments of one sheet-metal face into `target_sketch`.
    pub fn project_flat_pattern_segments_into_sketch(
        &mut self,
        feature: FeatureId,
        face_key: Vec<u8>,
        segments: &[[[f64; 2]; 2]],
        target_sketch: DocumentSketchId,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<Vec<SketchEntityId>, String> {
        let placed = self
            .sketches
            .get(target_sketch)
            .map_err(|cause| cause.to_string())?;
        let already_projected = placed.geometry_projections().iter().any(|proj| {
            matches!(
                &proj.source,
                SketchProjectionSource::FlatPatternFace { feature: f, key, .. }
                    if *f == feature && key == &face_key
            )
        });
        if already_projected {
            return Ok(Vec::new());
        }
        let mut dst = placed.geometry().clone();
        let mut projections = placed.geometry_projections().to_vec();
        let mut created = Vec::new();
        for (idx, &[a, b]) in segments.iter().enumerate() {
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            if !len.is_finite() || len <= MIN_SEGMENT_LEN_CM {
                continue;
            }
            let index = u32::try_from(idx).map_err(|cause| cause.to_string())?;
            let source = SketchProjectionSource::FlatPatternFace {
                feature,
                key: face_key.clone(),
                index,
            };
            let proj = create_projected_line(&mut dst, target_sketch, a, b, source, ids)?;
            created.push(proj.entity);
            projections.push(proj);
        }
        if created.is_empty() {
            return Ok(created);
        }
        self.sketches
            .replace_geometry(target_sketch, dst)
            .map_err(|cause| cause.to_string())?;
        self.sketches
            .set_geometry_projections(target_sketch, projections)
            .map_err(|cause| cause.to_string())?;
        Ok(created)
    }
}
