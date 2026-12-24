// SPDX-License-Identifier: GPL-2.0-only
//! The inputs of the constraint window on a copy of the assembly: the changes, their conflicts,
//! and the outlines of the components that move.

use super::{
    definition::{DraftValues, requests},
    window::{RelationshipWindow, Segments},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::types::Matrix;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiConstraintDraft, GuiConstraintKind};
use oblikovati_workspace::{DocumentFiles, RelationshipChange};

const PREVIEW_COLOR: [f32; 4] = [0.95, 0.65, 0.15, 1.0];
const SIDE_COLORS: [[f32; 4]; 3] = [
    [0.20, 0.55, 1.0, 1.0],
    [0.20, 0.85, 0.40, 1.0],
    [0.90, 0.35, 0.85, 1.0],
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Solve the inputs on a copy of the assembly, and write the prompt.
    pub(super) fn solve_relationship_draft(&mut self) {
        let Some(mut window) = self.frame.relationship.take() else {
            return;
        };
        let Some(draft) = window.draft.clone() else {
            return;
        };
        self.status_message = prompt(&draft).into();
        window.lines = self.side_lines(&draft);
        window.changes.clear();
        window.refusal.clear();
        window.has_conflict = false;
        match self.solved_changes(&window, &draft) {
            Ok((changes, has_conflict, lines)) => {
                (window.changes, window.has_conflict) = (changes, has_conflict);
                if draft.preview {
                    window.lines.push((PREVIEW_COLOR, lines));
                }
            }
            Err(reason) => window.refusal = reason,
        }
        self.frame.relationship = Some(window);
    }

    fn solved_changes(
        &mut self,
        window: &RelationshipWindow,
        draft: &GuiConstraintDraft,
    ) -> Result<(Vec<RelationshipChange>, bool, Segments), String> {
        let assembly = window
            .assembly
            .ok_or("expected an open assembly, got none")?;
        let values = self.draft_values(assembly, draft)?;
        let requests = requests(draft, &values)?.into_iter();
        let changes: Vec<_> = requests
            .map(|request| match window.editing {
                Some(key) => RelationshipChange::Replace(key, request),
                None => RelationshipChange::Add(request),
            })
            .collect();
        let (mut has_conflict, mut lines) = (false, Segments::new());
        for change in &changes {
            let solved = self.workspace.preview_relationship(assembly, change);
            let solved = solved.map_err(|cause| cause.to_string())?;
            has_conflict |= !solved.conflicts.is_empty();
            for (component, placement) in solved.moved {
                lines.extend(self.moved_outline(component, &placement)?);
            }
        }
        Ok((changes, has_conflict, lines))
    }

    fn draft_values(
        &self,
        assembly: DocumentId,
        draft: &GuiConstraintDraft,
    ) -> Result<DraftValues, String> {
        let Some((_, unit, _)) = draft.kind.value() else {
            return Ok(DraftValues::default());
        };
        let read = |text: &String| {
            let value = self.workspace.assembly_quantity(assembly, text, unit);
            value.map_err(|cause| cause.to_string())
        };
        Ok(DraftValues {
            value: read(&draft.value)?,
            maximum: draft.maximum.as_ref().map(read).transpose()?,
            minimum: draft.minimum.as_ref().map(read).transpose()?,
        })
    }

    fn side_lines(&mut self, draft: &GuiConstraintDraft) -> Vec<([f32; 4], Segments)> {
        let mut lines = Vec::new();
        for (sides, color) in draft.sides.iter().zip(SIDE_COLORS) {
            for side in sides.iter().filter(|side| side.item.contains(':')) {
                // A side without an outline stays in the list of the window.
                let outline = self.outline_of(&side.item).ok();
                lines.extend(outline.map(|outline| (color, outline.to_vec())));
            }
        }
        lines
    }

    fn moved_outline(&mut self, component: u64, to: &Matrix) -> Result<Segments, String> {
        let from = self.placed_component(component)?.transform;
        let outline = self.outline_of(&format!("occurrence/{component}"))?;
        let place = |point: [f64; 3]| placed(to, taken_back(&from, point));
        Ok(outline.iter().map(|line| line.map(place)).collect())
    }
}

const fn prompt(draft: &GuiConstraintDraft) -> &'static str {
    match (draft.active, draft.kind) {
        (0, _) => "Select the first geometry to constrain",
        (1, _) => "Select the second geometry to constrain",
        (_, GuiConstraintKind::Symmetry) => "Select the symmetry plane",
        _ => "Select a reference vector",
    }
}

fn placed(at: &Matrix, [x, y, z]: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| {
        let cells = &at.cells[row * 4..row * 4 + 4];
        cells[0] * x + cells[1] * y + cells[2] * z + cells[3]
    })
}

/// The point in the component; the inverse of a rigid placement is its transposed turn.
fn taken_back(at: &Matrix, point: [f64; 3]) -> [f64; 3] {
    let moved: [f64; 3] = std::array::from_fn(|row| point[row] - at.cells[row * 4 + 3]);
    std::array::from_fn(|column| {
        (0..3)
            .map(|row| at.cells[row * 4 + column] * moved[row])
            .sum()
    })
}
