// SPDX-License-Identifier: GPL-2.0-only
//! What a body shows that does not change its shape: thread lines, marks, and face colors.
//!
//! A feature makes a new body. Without this module, a second thread removed the lines of the
//! first one, and a mark removed the colors of a finish (#4424).
use super::*;
use crate::kernel::BlendNamedTopology;

/// Give `named` all that `body` shows, for a feature that keeps the shape of the body.
pub(super) fn inherit_display(named: &mut BlendNamedTopology, body: &NamedSolid) {
    named.set_thread_overlays(body.thread_overlay_triangles().to_vec());
    named.set_mark_overlays(body.mark_overlay_triangles().to_vec());
    named.set_finish_face_colors(body.finish_face_colors().cloned().unwrap_or_default());
}

impl CertifiedNamedSolidEvaluator<'_> {
    /// Keep the color of each face of `body` that `result` still has.
    pub(super) fn keep_face_colors(
        &self,
        body: &NamedSolid,
        mut result: NamedSolid,
    ) -> Result<NamedSolid, String> {
        let Some(before) = body.finish_face_colors() else {
            return Ok(result);
        };
        let live = result.face_reference_keys(self.history, self.document)?;
        if let NamedSolid::Derived(named) = &mut result {
            let mut colors = before.clone();
            colors.retain(|key, _| live.contains(key));
            // The colors of the feature itself win over the earlier ones.
            colors.extend(named.finish_face_colors().clone());
            named.set_finish_face_colors(colors);
        }
        Ok(result)
    }
}
