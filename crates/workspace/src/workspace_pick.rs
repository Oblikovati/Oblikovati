// SPDX-License-Identifier: GPL-2.0-only
//! Pick what the active Part shows under a view line.

use crate::{DocumentFiles, Workspace, WorkspaceError, workspace_component_pick::ViewSight};
use oblikovati_api::wire::ViewportPickedEvent;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, PartDocument};
use std::sync::Arc;

impl<F: DocumentFiles> Workspace<F> {
    /// Return the nearest exact surface point on `line` (point, direction) as a pick event without
    /// an ID, or `None` when the line meets no model face. Each item of `spans` is a visible part
    /// of the line, `[enter, leave]`, and is true when a section cap closes the model at `enter`.
    ///
    /// An Assembly gives the face of a component: the point and the normal are in the frame of the
    /// assembly, the UV stays that of the face, and each key names the component first, as in
    /// `occurrence/2/face:<key>` (#4378). A body on a reference layer is not picked (#4430).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.pick_active_surface(line, &[]).is_err());
    /// ```
    pub fn pick_active_surface(
        &mut self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
    ) -> Result<Option<ViewportPickedEvent>, WorkspaceError> {
        if self.active_assembly().is_some() {
            return self.pick_component_surface(line, spans);
        }
        let id = self.active_part("a Part or an Assembly")?;
        let (evaluated, part) = self.state.pickable_part(id)?;
        Ok(evaluated.pick_surface(part, line, spans)?)
    }

    /// The different points of the active Part under a view line, the nearest one first. The
    /// arguments are as in [`Self::pick_active_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.points_at(line, &[], [0.1, 0.0]).is_err(), "no part is open");
    /// ```
    pub fn points_at(
        &mut self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Vec<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.state.pickable_part(id)?;
        Ok(evaluated.points_at(part, line, spans, aperture)?)
    }

    /// The reference of the isoparametric curve that is nearest to the place `hit` on a spline
    /// surface of the active Part, or `None` for another surface (#4405).
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::ViewportPickedEvent;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.iso_curve_near(&ViewportPickedEvent::default()).is_err(), "no part is open");
    /// ```
    pub fn iso_curve_near(
        &mut self,
        hit: &ViewportPickedEvent,
    ) -> Result<Option<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, _) = self.part_with_result(id)?;
        Ok(evaluated.iso_curve_near(hit)?)
    }

    /// Return the item of `kind` that the active Part shows at the cursor, in the text that a
    /// panel selector takes. An Assembly gives `occurrence/<number>` for a component, with
    /// `/face:<key>` or `/edge:<key>` after it for the geometry of its part. `aperture` is the pick radius at the start of `line` and its growth
    /// per centimeter; `line` and `spans` are as in [`Self::pick_active_surface`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.pick_active_item(SelectorKind::Face, line, &[], [0.1, 0.0]).is_err());
    /// ```
    pub fn pick_active_item(
        &mut self,
        kind: SelectorKind,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<String>, WorkspaceError> {
        self.pick_item_beside(None, kind, line, spans, aperture)
    }

    /// As [`Self::pick_active_item`], but the component `other` of the assembly is not there. A
    /// relationship needs a second component, and two components can be at the same place (#4378).
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let picked = ws.pick_item_beside(Some(1), SelectorKind::Face, line, &[], [0.1, 0.0]);
    /// assert!(picked.is_err());
    /// ```
    pub fn pick_item_beside(
        &mut self,
        other: Option<u64>,
        kind: SelectorKind,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<String>, WorkspaceError> {
        if self.active_assembly().is_some() {
            let sight = ViewSight {
                line,
                spans: spans.to_vec(),
                aperture,
            };
            return self.pick_component_item(kind, &sight, other);
        }
        self.pick_part_or_occurrence(kind, line, spans, aperture)
    }

    fn pick_part_or_occurrence(
        &mut self,
        kind: SelectorKind,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<String>, WorkspaceError> {
        if kind == SelectorKind::Occurrence {
            return self.pick_occurrence(line, spans);
        }
        // A plain click on a keypoint selects its curve.
        let takes_keypoints = kind == SelectorKind::Vertex && self.repl().active_tool().is_some();
        let id = self.picked_part()?;
        let (evaluated, part) = self.state.pickable_part(id)?;
        let item = match takes_keypoints {
            true => evaluated.pick_point_or_keypoint(part, line, spans, aperture),
            false => evaluated.pick_item(part, kind, line, spans, aperture),
        };
        Ok(item?)
    }

    /// Return the item of `kind` at the cursor for a 3D sketch tool, and the position where the
    /// click found it. The items are as in [`EvaluatedPart::pick_spatial_item`], and the other
    /// arguments are as in [`Self::pick_active_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// let picked = ws.pick_spatial_item(SelectorKind::Vertex, line, &[], [0.1, 0.0]);
    /// assert!(picked.is_err(), "no part is open");
    /// ```
    pub fn pick_spatial_item(
        &mut self,
        kind: SelectorKind,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<(String, [f64; 3])>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.pick_spatial_item(part, kind, line, spans, aperture)?)
    }

    /// The edges that one click selects in the active Part. The rules are as in
    /// [`EvaluatedPart::edge_group`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.edge_group(&[], "Chain", [0.0; 3]).is_err(), "no part is open");
    /// ```
    pub fn edge_group(
        &mut self,
        items: &[String],
        rule: &str,
        at: [f64; 3],
    ) -> Result<Vec<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, _) = self.part_with_result(id)?;
        Ok(evaluated.edge_group(items, rule, at)?)
    }

    /// Change a Model Browser row of the active Part into the item that a selector of `kind`
    /// takes. The rows are as in [`EvaluatedPart::row_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::SelectorKind;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.row_item(SelectorKind::Axis, "origin/axis/x").is_err(), "no part is open");
    /// ```
    pub fn row_item(&mut self, kind: SelectorKind, row: &str) -> Result<String, WorkspaceError> {
        if self.active_assembly().is_some() {
            return self.component_row_item(kind, row);
        }
        let id = self.picked_part()?;
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.row_item(part, kind, row)?)
    }

    /// The only closed profile in the visible sketches of the active Part, as in
    /// [`EvaluatedPart::only_profile`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.only_profile().is_err(), "no part is open");
    /// ```
    pub fn only_profile(&mut self) -> Result<Option<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.only_profile(part)?)
    }

    pub(crate) fn part_with_result(
        &mut self,
        id: DocumentId,
    ) -> Result<(Arc<EvaluatedPart>, &PartDocument), WorkspaceError> {
        let evaluated = self.evaluate_part(id)?;
        let part = self.document(id).and_then(|doc| doc.as_part());
        let part = part.ok_or_else(|| {
            WorkspaceError::Invalid(format!("pick in document {id:?}: expected an open Part"))
        })?;
        Ok((evaluated, part.document()))
    }

    pub(crate) fn picked_part(&self) -> Result<DocumentId, WorkspaceError> {
        self.active_part("a Part")
    }

    fn active_part(&self, expected: &str) -> Result<DocumentId, WorkspaceError> {
        let document = self.active_document();
        let part = document.filter(|doc| doc.as_part().is_some());
        part.map(|doc| doc.id()).ok_or_else(|| {
            let kind = document.map(|doc| doc.kind());
            WorkspaceError::Invalid(format!(
                "surface pick in active document {kind:?}: expected {expected}"
            ))
        })
    }
}
