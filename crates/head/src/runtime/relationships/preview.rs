// SPDX-License-Identifier: GPL-2.0-only
//! The inputs of the constraint window on a copy of the assembly: the changes, their conflicts,
//! and the outlines of the components that move.

use super::{
    animation::Animation,
    definition::{DraftValues, requests},
    manipulator::JointFrame,
    window::{RelationshipWindow, Segments},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::types::Matrix;
use oblikovati_command_core::{GeometryKind, ModelItem};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiConstraintDraft, GuiConstraintKind, GuiJointKind};
use oblikovati_workspace::{
    DocumentFiles, RelationshipChange, RelationshipKey, RelationshipRequest,
};

pub(super) const PREVIEW_COLOR: [f32; 4] = [0.95, 0.65, 0.15, 1.0];
const SIDE_COLORS: [[f32; 4]; 3] = [
    [0.20, 0.55, 1.0, 1.0],
    [0.20, 0.85, 0.40, 1.0],
    [0.90, 0.35, 0.85, 1.0],
];

/// What one request of the window does, before the assembly changes.
pub(super) struct SolvedRequest {
    change: RelationshipChange,
    has_conflict: bool,
    /// The components that move, with their new placement.
    pub(super) moved: Vec<(u64, Matrix)>,
    frame: Option<JointFrame>,
}

/// What all requests of the window do together.
#[derive(Default)]
struct SolvedDraft {
    changes: Vec<RelationshipChange>,
    has_conflict: bool,
    range_error: Option<String>,
    lines: Segments,
    frame: Option<JointFrame>,
}

impl RelationshipWindow {
    fn show(&mut self, solved: Result<SolvedDraft, String>, preview: bool) {
        self.refusal.clear();
        self.range_error = None;
        self.animation = Animation::default();
        let solved = solved.unwrap_or_else(|reason| {
            self.refusal = reason;
            SolvedDraft::default()
        });
        if let Some(ref err) = solved.range_error {
            self.refusal.clone_from(err);
        }
        self.range_error = solved.range_error;
        (self.changes, self.has_conflict) = (solved.changes, solved.has_conflict);
        self.preview = if preview {
            solved.lines
        } else {
            Segments::new()
        };
        self.keep_manipulator(solved.frame);
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Solve the inputs on a copy of the assembly, and write the prompt.
    pub(super) fn solve_relationship_draft(&mut self) {
        let Some(mut window) = self.frame.relationship.take() else {
            return;
        };
        let Some(draft) = window.draft.clone() else {
            return;
        };
        let draft = self.resolved_joint(draft);
        window.draft = Some(draft.clone());
        self.status_message = prompt(&draft).into();
        window.lines = self.side_lines(&draft);
        let solved = self.solved_changes(&window, &draft);
        let show_preview = draft.preview
            && (!draft.suppressed || matches!(draft.kind, GuiConstraintKind::Joint(_)));
        window.show(solved, show_preview);
        if let Some(assembly) = window.assembly {
            self.read_edited_value(assembly, &mut window.manipulator);
        }
        self.frame.relationship = Some(window);
    }

    fn solved_changes(
        &mut self,
        window: &RelationshipWindow,
        draft: &GuiConstraintDraft,
    ) -> Result<SolvedDraft, String> {
        let assembly = window
            .assembly
            .ok_or("expected an open assembly, got none")?;
        let values = self.draft_values(assembly, draft)?;
        let built = requests(draft, &values)?;
        if let Some(err) = range_violation(draft, &values) {
            return Ok(range_error_draft(err));
        }
        if built.len() > 1 && window.editing.is_none() {
            return self.solved_batch(assembly, built);
        }
        self.solved_each(assembly, window.editing, built)
    }

    fn solved_each(
        &mut self,
        assembly: DocumentId,
        editing: Option<RelationshipKey>,
        built: Vec<RelationshipRequest>,
    ) -> Result<SolvedDraft, String> {
        let mut all = SolvedDraft::default();
        for request in built {
            let solved = self.solved_request(assembly, editing, request)?;
            self.merge_solved_request(&mut all, solved)?;
        }
        Ok(all)
    }

    fn solved_batch(
        &mut self,
        assembly: DocumentId,
        built: Vec<RelationshipRequest>,
    ) -> Result<SolvedDraft, String> {
        let changes: Vec<_> = built.into_iter().map(RelationshipChange::Add).collect();
        let solved = self.workspace.preview_relationships(assembly, &changes);
        let solved = solved.map_err(|cause| cause.to_string())?;
        let mut all = SolvedDraft {
            changes,
            has_conflict: !solved.conflicts.is_empty(),
            frame: solved.frame,
            ..SolvedDraft::default()
        };
        for (component, placement) in solved.moved {
            all.lines.extend(self.moved_outline(component, &placement)?);
        }
        Ok(all)
    }

    fn merge_solved_request(
        &mut self,
        all: &mut SolvedDraft,
        solved: SolvedRequest,
    ) -> Result<(), String> {
        all.changes.push(solved.change);
        all.has_conflict |= solved.has_conflict;
        all.frame = solved.frame;
        for (component, placement) in solved.moved {
            all.lines.extend(self.moved_outline(component, &placement)?);
        }
        Ok(())
    }

    /// Solve one request on a copy of the assembly.
    pub(super) fn solved_request(
        &mut self,
        assembly: DocumentId,
        editing: Option<RelationshipKey>,
        request: RelationshipRequest,
    ) -> Result<SolvedRequest, String> {
        let change = match editing {
            Some(key) => RelationshipChange::Replace(key, request),
            None => RelationshipChange::Add(request),
        };
        let solved = self.workspace.preview_relationship(assembly, &change);
        let solved = solved.map_err(|cause| cause.to_string())?;
        Ok(SolvedRequest {
            has_conflict: !solved.conflicts.is_empty(),
            moved: solved.moved,
            frame: solved.frame,
            change,
        })
    }

    pub(super) fn draft_values(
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
            linear: self.motion_values(assembly, draft, false)?,
            angular: self.motion_values(assembly, draft, true)?,
        })
    }

    /// The start, the position, and the end of a motion that the joint has.
    fn motion_values(
        &self,
        assembly: DocumentId,
        draft: &GuiConstraintDraft,
        is_turn: bool,
    ) -> Result<[Option<f64>; 3], String> {
        let GuiConstraintKind::Joint(kind) = draft.kind else {
            return Ok([None; 3]);
        };
        let (turns, slides) = kind.motions();
        let (range, unit, has_motion) = match is_turn {
            true => (&draft.joint.angular, "deg", turns),
            false => (&draft.joint.linear, "mm", slides),
        };
        if !has_motion {
            return Ok([None; 3]);
        }
        self.parse_motion_range(assembly, range, unit)
    }

    fn parse_motion_range(
        &self,
        assembly: DocumentId,
        range: &oblikovati_gui::GuiJointRange,
        unit: &str,
    ) -> Result<[Option<f64>; 3], String> {
        let current = Some(&range.current).filter(|text| !text.is_empty());
        let texts = [range.start.as_ref(), current, range.end.as_ref()];
        let mut values = [None; 3];
        for (value, text) in values.iter_mut().zip(texts) {
            if let Some(text) = text {
                let read = self.workspace.assembly_quantity(assembly, text, unit);
                *value = Some(read.map_err(|cause| cause.to_string())?);
            }
        }
        Ok(values)
    }

    /// Two closed edges have a common axis, thus Automatic gives a turn there; all other origins
    /// give a rigid joint.
    fn resolved_joint(&mut self, mut draft: GuiConstraintDraft) -> GuiConstraintDraft {
        let is_open = draft.kind == GuiConstraintKind::Joint(GuiJointKind::Automatic);
        let [Some(a), Some(b)] = [draft.sides[0].first(), draft.sides[1].first()] else {
            return draft;
        };
        if is_open {
            let round = self.is_closed_edge(&a.item) && self.is_closed_edge(&b.item);
            let kind = if round {
                GuiJointKind::Rotational
            } else {
                GuiJointKind::Rigid
            };
            draft.kind = GuiConstraintKind::Joint(kind);
        }
        draft
    }

    pub(super) fn is_closed_edge(&mut self, item: &str) -> bool {
        let geometry = ModelItem::of(item).geometry();
        if geometry.is_none_or(|it| it.kind != GeometryKind::Edge) {
            return false;
        }
        let outline = self.outline_of(item).ok();
        outline.is_some_and(|lines| match (lines.first(), lines.last()) {
            (Some(first), Some(last)) => lines.len() > 1 && first[0] == last[1],
            _ => false,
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

    pub(super) fn moved_outline(
        &mut self,
        component: u64,
        to: &Matrix,
    ) -> Result<Segments, String> {
        let from = self.placed_component(component)?.transform;
        let outline = self.outline_of(&format!("occurrence/{component}"))?;
        let place = |point: [f64; 3]| placed(to, taken_back(&from, point));
        Ok(outline.iter().map(|line| line.map(place)).collect())
    }
}

const fn prompt(draft: &GuiConstraintDraft) -> &'static str {
    match draft.joint.aligning {
        Some(0) => return "Select the direction of the first origin",
        Some(_) => return "Select the direction of the second origin",
        None => {}
    }
    match (draft.active, draft.kind) {
        (0, GuiConstraintKind::Joint(_)) => "Select an origin on the first component",
        (_, GuiConstraintKind::Joint(_)) => "Select an origin on the next component",
        (0, _) => "Select the first geometry to constrain",
        (1, _) if draft.multiselect && !draft.sides[1].is_empty() => {
            "Select the second geometry to constrain (Ctrl+click to deselect)"
        }
        (1, _) => "Select the second geometry to constrain",
        (_, GuiConstraintKind::Symmetry) => "Select the symmetry plane",
        _ => "Select a reference vector",
    }
}

fn range_error_draft(err: String) -> SolvedDraft {
    SolvedDraft {
        range_error: Some(err),
        ..Default::default()
    }
}

fn range_violation(draft: &GuiConstraintDraft, values: &DraftValues) -> Option<String> {
    if !draft.kind.has_limits_for(draft.solution) {
        return None;
    }
    const RANGE_MSG: &str = "The expression evaluates outside the expected range.";
    if let (Some(min), Some(max)) = (values.minimum, values.maximum)
        && min > max + 1e-9
    {
        return Some(RANGE_MSG.into());
    }
    if draft.resting
        && (values.minimum.is_some_and(|min| values.value < min - 1e-9)
            || values.maximum.is_some_and(|max| values.value > max + 1e-9))
    {
        return Some(RANGE_MSG.into());
    }
    None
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
