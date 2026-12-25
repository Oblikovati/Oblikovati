// SPDX-License-Identifier: GPL-2.0-only
//! Select the irregular members of a pattern in the view, and show the size that they have (#4432).

use crate::{Workspace, part_panel_commit::feature_kind, types::WorkspaceError};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::{DatumFeatureId, DocumentId};
use oblikovati_part::PartFeatureSlice;
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

/// The member fields, the size field of the same row, and the direction of that size.
const ROWS: [(&str, &str, usize); 3] = [
    ("members", "member_angle", 0),
    ("members1", "member_distance1", 0),
    ("members2", "member_distance2", 1),
];

/// The pattern in the open panel.
struct OpenPattern {
    document: DocumentId,
    slice: PartFeatureSlice,
    target: Option<DatumFeatureId>,
    values: BTreeMap<String, PanelValue>,
}

impl<F: DocumentFiles> Workspace<F> {
    /// The occurrence at the first surface that the view line meets.
    pub(crate) fn pick_occurrence(
        &mut self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
    ) -> Result<Option<String>, WorkspaceError> {
        let Some(pattern) = self.open_pattern() else {
            let expected = "occurrence pick: expected an open panel of a pattern";
            return Err(WorkspaceError::Invalid(expected.into()));
        };
        let (evaluated, part) = self.part_with_result(pattern.document)?;
        let Some(hit) = evaluated.pick_surface(part, line, spans)? else {
            return Ok(None);
        };
        let part = part.clone();
        let eval = self.state.dependencies.part_service_mut(pattern.document);
        let OpenPattern {
            slice,
            target,
            values,
            ..
        } = pattern;
        Ok(slice.occurrence_at(&part, eval, target, &values, hit.point)?)
    }

    /// Show the present size of the first member of a row that has no size yet.
    pub(crate) fn follow_pattern_member(&mut self, field_id: &str) {
        let row = ROWS.into_iter().find(|(members, ..)| *members == field_id);
        let Some(((members, size, direction), pattern)) = row.zip(self.open_pattern()) else {
            return;
        };
        let Some(PanelValue::Selection(items)) = pattern.values.get(members) else {
            return;
        };
        let (Some(item), false) = (items.first(), pattern.values.contains_key(size)) else {
            return;
        };
        // Without a size the panel shows zero, and the preview tells the reason of the failure.
        if let Ok(value) = self.member_size(&pattern, (item, direction)) {
            self.state.repl.apply_panel_edit(size, value);
        }
    }

    fn member_size(
        &mut self,
        pattern: &OpenPattern,
        member: (&str, usize),
    ) -> Result<PanelValue, WorkspaceError> {
        let part = self
            .state
            .require_part(pattern.document)?
            .document()
            .clone();
        let eval = self.state.dependencies.part_service_mut(pattern.document);
        let OpenPattern {
            slice,
            target,
            values,
            ..
        } = pattern;
        Ok(slice.occurrence_size(&part, eval, *target, values, member)?)
    }

    fn open_pattern(&self) -> Option<OpenPattern> {
        let tool = self.repl().active_tool()?;
        let target = match tool.launch_mode() {
            ToolLaunchMode::Edit { target_id } => Some(DatumFeatureId(target_id.raw())),
            ToolLaunchMode::Create => None,
        };
        Some(OpenPattern {
            document: self.picked_part().ok()?,
            slice: PartFeatureSlice::new(feature_kind(tool.command_id())?),
            target,
            values: tool.commit_values(),
        })
    }
}
