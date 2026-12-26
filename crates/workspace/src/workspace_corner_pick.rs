// SPDX-License-Identifier: GPL-2.0-only
//! A corner of a flat face of a component, for the origin of a joint (#4378).

use crate::{
    DocumentFiles, Workspace, WorkspaceError,
    workspace_component_pick::{FrontFace, Point, ViewSight, face_frame, face_text},
};

/// How far from the plane of the face, in cm, a vertex of its border can be.
const ON_FACE: f64 = oblikovati_foundation::LENGTH_TOLERANCE_CM;

impl<F: DocumentFiles> Workspace<F> {
    /// The flat face at the cursor as `occurrence/2/face:<key>`, and the key of its vertex that is
    /// inside the pick radius. `None` when no vertex of the front face is there. The arguments are
    /// as in [`Self::pick_item_beside`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.pick_face_corner(None, line, &[], [0.1, 0.0]).is_err());
    /// ```
    pub fn pick_face_corner(
        &mut self,
        other: Option<u64>,
        line: [Point; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<(String, String)>, WorkspaceError> {
        let sight = ViewSight {
            line,
            spans: spans.to_vec(),
            aperture,
        };
        let shown = self.shown_beside(other)?;
        let Some(front) = self.front_face(&shown, &sight)? else {
            return Ok(None);
        };
        let corner = self.corner_of_face(&front, &sight)?;
        Ok(corner.map(|key| (face_text(&front), key)))
    }

    /// The vertex of the component at the cursor, when it is in the plane of the flat face.
    fn corner_of_face(
        &self,
        front: &FrontFace<'_>,
        sight: &ViewSight,
    ) -> Result<Option<String>, WorkspaceError> {
        let placed = front.placed;
        let Some([origin, _, _, normal]) = face_frame(placed, &front.face_key) else {
            return Ok(None);
        };
        let (local, _) = sight.in_component(placed);
        let part = self.component_part(&placed.occurrence_path)?;
        let shape = &placed.part;
        let vertex = shape.pick_vertex(part, local.line, &local.spans, local.aperture)?;
        let height = |at: Point| (0..3).map(|i| (at[i] - origin[i]) * normal[i]).sum::<f64>();
        let vertex = vertex.filter(|(_, at)| height(*at).abs() <= ON_FACE);
        Ok(vertex.map(|(key, _)| key))
    }
}
