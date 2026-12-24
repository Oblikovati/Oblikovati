// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the Model Browser as selected items of an assembly, and the plane of an item
//! (#4308, #4428).

use crate::{
    DocumentFiles, Workspace, WorkspaceError,
    workspace_component_pick::{
        COMPONENT, Point, component_path, face_frame, is_sketch_kind, origin_plane, refused,
    },
};
use oblikovati_assembly::EvaluatedOccurrence;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Vec3;
use oblikovati_part::{EvaluatedPart, PartDocument};

const WORK_PLANE: &str = "plane/";

impl<F: DocumentFiles> Workspace<F> {
    /// Change a row of the Model Browser into the item that a selector of `kind` takes.
    pub(crate) fn component_row_item(
        &mut self,
        kind: SelectorKind,
        row: &str,
    ) -> Result<String, WorkspaceError> {
        if is_sketch_kind(kind) {
            return self.sketch_row_item(kind, row);
        }
        let takes_plane = matches!(kind, SelectorKind::Face | SelectorKind::WorkPlane);
        let is_component = component_path(row).is_ok_and(|(_, geometry)| geometry.is_none());
        if (takes_plane && origin_plane(row).is_some())
            || (kind == SelectorKind::Body && is_component)
        {
            return Ok(row.to_owned());
        }
        let own = match kind {
            SelectorKind::AnyEntity => Some(kind),
            _ => takes_plane.then_some(SelectorKind::WorkPlane),
        };
        if let Some(kind) = own.filter(|_| !row.starts_with(COMPONENT)) {
            return self.sketch_row_item(kind, row);
        }
        Err(refused(format!(
            "selected item {row:?}: expected an item for a {kind:?} selector"
        )))
    }

    /// The item for a row of a sketch or of a work feature of the assembly itself.
    fn sketch_row_item(&mut self, kind: SelectorKind, row: &str) -> Result<String, WorkspaceError> {
        let id = self.picked_assembly()?;
        let item =
            |sketches: &EvaluatedPart, part: &PartDocument| sketches.row_item(part, kind, row);
        self.state.read_sketch_owner(id, item)
    }

    /// A position on a selected plane of the active assembly, and its unit normal. The item is an
    /// origin plane, a work plane of the assembly, or a planar face of a component.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(ws.item_plane("origin/plane/xy").unwrap()[1], [0.0, 0.0, 1.0]);
    /// assert!(ws.item_plane("occurrence/1").is_err(), "a component is not a plane");
    /// ```
    pub fn item_plane(&mut self, item: &str) -> Result<[[f64; 3]; 2], WorkspaceError> {
        if let Some(normal) = origin_plane(item) {
            return Ok([[0.0; 3], normal]);
        }
        if item.starts_with(WORK_PLANE) {
            let id = self.picked_assembly()?;
            let axes = |own: &EvaluatedPart, part: &PartDocument| own.item_axes(part, item);
            let [origin, x, y] = self.state.read_sketch_owner(id, axes)?;
            return Ok([origin, Vec3::cross(x, y)]);
        }
        let shown = self.shown_components()?;
        placed_plane(&shown, item).ok_or_else(|| {
            let expected = "expected a planar face, a work plane, or an origin plane";
            refused(format!("selected plane {item:?}: {expected}"))
        })
    }
}

/// The plane of a selected face in the assembly; none when the item is not a planar face.
fn placed_plane(shown: &[EvaluatedOccurrence], item: &str) -> Option<[Point; 2]> {
    let (path, geometry) = component_path(item).ok()?;
    let key = geometry?.strip_prefix("face:")?;
    let placed = shown.iter().find(|it| it.occurrence_path == path)?;
    let [origin, _, _, normal] = face_frame(placed, key)?;
    let origin = placed.point_in_assembly(origin);
    Some([origin, placed.normal_in_assembly(normal)])
}
