// SPDX-License-Identifier: GPL-2.0-only
//! The general Plane, Axis, and Point commands: a selected item goes to the field for its kind,
//! thus the user does not select a field first (#4432).
use super::{SelectorField, selector_fields};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_workspace::DocumentFiles;

const COMMANDS: [&str; 3] = [
    "WorkPlane.FromGeometry",
    "WorkAxis.FromGeometry",
    "WorkPoint.FromGeometry",
];
/// The small items come first: a face is below each of its corners and edges.
const ORDER: [SelectorKind; 5] = [
    SelectorKind::Vertex,
    SelectorKind::Edge,
    SelectorKind::Axis,
    SelectorKind::WorkPlane,
    SelectorKind::Face,
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The fields in the order that a click looks for items; none when the panel does not sort.
    /// The field that the user selected comes first, and the other fields get the items that it
    /// cannot take.
    fn sorted_fields(&self) -> Vec<SelectorField> {
        let tool = self.workspace.repl().active_tool();
        let sorts = tool.is_some_and(|tool| COMMANDS.contains(&tool.command_id()));
        let spec = self.shell.property_panel().active_spec();
        let Some(spec) = spec.filter(|_| sorts) else {
            return Vec::new();
        };
        let fields = selector_fields(spec);
        let of_kind = |kind: &SelectorKind| fields.iter().find(|field| field.kind == *kind);
        let chosen = self.shell.property_panel().active_selector();
        let chosen = chosen.filter(|_| self.frame.datum_field_chosen);
        let first = fields
            .iter()
            .find(|field| Some(field.id.as_str()) == chosen);
        let others = ORDER.iter().filter_map(of_kind);
        let others = others.filter(|field| first.is_none_or(|first| first.id != field.id));
        first.into_iter().chain(others).cloned().collect()
    }

    /// The item at the pixel with the field for its kind.
    pub(super) fn sorted_item_at(
        &mut self,
        position: [i32; 2],
    ) -> Result<Option<(SelectorField, String)>, String> {
        for field in self.sorted_fields() {
            if let Some(item) = self.item_at(field.kind, position)? {
                // The next item can be of a different kind.
                self.frame.datum_field_chosen = false;
                return Ok(Some((field, item)));
            }
        }
        Ok(None)
    }

    /// The item of a browser row with the field for its kind.
    pub(super) fn sorted_row(&mut self, row: &str) -> Option<(SelectorField, String)> {
        let mut fields = self.sorted_fields().into_iter();
        let found = fields.find_map(|field| {
            let item = self.workspace.row_item(field.kind, row).ok()?;
            Some((field, item))
        })?;
        self.frame.datum_field_chosen = false;
        Some(found)
    }
}
