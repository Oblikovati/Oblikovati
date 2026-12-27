// SPDX-License-Identifier: GPL-2.0-only
//! What a body shows that does not change its shape: thread lines, marks, and face colors.
//!
//! A feature makes a new body. Without this module, a second thread removed the lines of the
//! first one, and a mark removed the colors of a finish (#4424).
use super::*;
use crate::kernel::{
    BlendNamedTopology,
    prism::{FaceLines, named::face_geom_match::project_point_to_face},
};

/// The points of a line are not farther than this from their face: the lift of the line above the
/// face, and half of its width at the end of the face.
const LINE_REACH_CM: f64 = 0.02; // tol:display

/// Give `named` all that `body` shows, for a feature that keeps the shape of the body.
pub(super) fn inherit_display(named: &mut BlendNamedTopology, body: &NamedSolid) {
    named.set_thread_overlays(body.thread_overlays().to_vec());
    named.set_mark_overlays(body.mark_overlays().to_vec());
    named.set_finish_face_colors(body.finish_face_colors().cloned().unwrap_or_default());
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// Keep what `body` shows on each face that `result` still has.
    pub(super) fn keep_display(
        &self,
        body: &NamedSolid,
        mut result: NamedSolid,
    ) -> Result<NamedSolid, String> {
        let colors = body.finish_face_colors().filter(|c| !c.is_empty());
        let has_lines = !body.thread_overlays().is_empty() || !body.mark_overlays().is_empty();
        if colors.is_none() && !has_lines {
            return Ok(result);
        }
        let live = result.face_reference_keys(self.history, self.document)?;
        let threads = self.kept_lines(body, &result, &live, NamedSolid::thread_overlays)?;
        let marks = self.kept_lines(body, &result, &live, NamedSolid::mark_overlays)?;
        if let NamedSolid::Derived(named) = &mut result {
            apply_kept_display(named, colors, &live, threads, marks);
        }
        Ok(result)
    }

    fn kept_lines(
        &self,
        body: &NamedSolid,
        result: &NamedSolid,
        live: &[Vec<u8>],
        lines: impl Fn(&NamedSolid) -> &[FaceLines],
    ) -> Result<Vec<FaceLines>, String> {
        if !lines(result).is_empty() {
            return Ok(lines(result).to_vec());
        }
        let mut kept = Vec::new();
        for on_face in lines(body).iter().filter(|l| live.contains(&l.face)) {
            if let Some(trimmed) = self.keep_face_lines(body, result, on_face)? {
                kept.push(trimmed);
            }
        }
        Ok(kept)
    }

    fn keep_face_lines(
        &self,
        body: &NamedSolid,
        result: &NamedSolid,
        on_face: &FaceLines,
    ) -> Result<Option<FaceLines>, String> {
        let before = body.native_face(self.history, self.document, &on_face.face)?;
        let after = result.native_face(self.history, self.document, &on_face.face)?;
        if before.is_same(after) {
            return Ok(Some(on_face.clone()));
        }
        let triangles = lines_on_face(&on_face.triangles, after)?;
        Ok((!triangles.is_empty()).then(|| FaceLines {
            face: on_face.face.clone(),
            triangles,
        }))
    }
}

fn apply_kept_display(
    named: &mut BlendNamedTopology,
    colors: Option<&std::collections::BTreeMap<Vec<u8>, [f32; 4]>>,
    live: &[Vec<u8>],
    threads: Vec<FaceLines>,
    marks: Vec<FaceLines>,
) {
    let mut kept = colors.cloned().unwrap_or_default();
    kept.retain(|k, _| live.contains(k));
    kept.extend(named.finish_face_colors().clone());
    named.set_finish_face_colors(kept);
    named.set_thread_overlays(threads);
    named.set_mark_overlays(marks);
}

/// The quads whose two opposite corners are still at the face.
fn lines_on_face(
    triangles: &[crate::kernel::DisplayTriangle],
    face: &Shape,
) -> Result<Vec<crate::kernel::DisplayTriangle>, String> {
    let mut kept = Vec::with_capacity(triangles.len());
    for quad in triangles.chunks(2) {
        let [start, _, end] = quad[0].positions;
        let is_near = |point| -> Result<bool, String> {
            let found = project_point_to_face(point, face)?;
            Ok(found.is_some_and(|(distance, _)| distance <= LINE_REACH_CM))
        };
        if is_near(start)? && is_near(end)? {
            kept.extend_from_slice(quad);
        }
    }
    Ok(kept)
}
