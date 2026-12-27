// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the Model Browser as selected items of an assembly, and the plane of an item
//! (#4308, #4428).

use crate::{
    DocumentFiles, Workspace, WorkspaceError,
    workspace_component_pick::{
        Point, component_face, component_path, face_frame, is_sketch_kind, origin_plane, refused,
    },
};
use oblikovati_assembly::EvaluatedOccurrence;
use oblikovati_command_core::{ModelItem, SelectorKind, WorkFeatureKind};
use oblikovati_foundation::Vec3;
use oblikovati_part::{EvaluatedPart, PartDocument};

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
        if is_direct_component_row(kind, row) {
            return Ok(row.to_owned());
        }
        if let Some(own) = assembly_own_row_kind(kind, row) {
            return self.sketch_row_item(own, row);
        }
        Err(refused(format!(
            "selected item {row:?}: expected an item for a {kind:?} selector"
        )))
    }
}

fn is_direct_component_row(kind: SelectorKind, row: &str) -> bool {
    let takes_plane = matches!(kind, SelectorKind::Face | SelectorKind::WorkPlane);
    let is_component = component_path(row).is_ok_and(|(_, geometry)| geometry.is_none());
    (takes_plane && origin_plane(row).is_some()) || (kind == SelectorKind::Body && is_component)
}

fn assembly_own_row_kind(kind: SelectorKind, row: &str) -> Option<SelectorKind> {
    if row.starts_with(ModelItem::COMPONENT_PREFIX) {
        return None;
    }
    match kind {
        SelectorKind::AnyEntity => Some(kind),
        SelectorKind::Face | SelectorKind::WorkPlane => Some(SelectorKind::WorkPlane),
        _ => None,
    }
}

impl<F: DocumentFiles> Workspace<F> {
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
        if ModelItem::of(item).datum_kind() == Some(WorkFeatureKind::Plane) {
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
    let (path, key) = component_face(item)?;
    let placed = shown.iter().find(|it| it.occurrence_path == path)?;
    let [origin, _, _, normal] = face_frame(placed, key)?;
    let origin = placed.point_in_assembly(origin);
    Some([origin, placed.normal_in_assembly(normal)])
}

/// The origin and the two axes in the assembly of a planar face of a shown component.
pub(crate) fn component_face_axes(
    evaluated: &oblikovati_assembly::EvaluatedAssembly,
    item: &str,
) -> Result<[Point; 3], WorkspaceError> {
    let (placed, [origin, x, y, _]) = find_component_face_frame(evaluated, item)?;
    let start = placed.point_in_assembly(origin);
    let along = |axis: Point| {
        let end = placed.point_in_assembly(std::array::from_fn(|i| origin[i] + axis[i]));
        std::array::from_fn(|i| end[i] - start[i])
    };
    Ok([start, along(x), along(y)])
}

fn find_component_face_frame<'a>(
    evaluated: &'a oblikovati_assembly::EvaluatedAssembly,
    item: &str,
) -> Result<(&'a EvaluatedOccurrence, [Point; 4]), WorkspaceError> {
    component_face(item)
        .and_then(|(path, key)| {
            let placed = evaluated
                .occurrences()
                .iter()
                .find(|it| it.occurrence_path == path)?;
            Some((placed, face_frame(placed, key)?))
        })
        .ok_or_else(|| {
            refused(format!(
                "selected plane {item:?}: expected a planar face of a component"
            ))
        })
}
