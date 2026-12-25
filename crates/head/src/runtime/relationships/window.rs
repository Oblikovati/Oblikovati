// SPDX-License-Identifier: GPL-2.0-only
//! Place Constraint and Edit Constraint. Each change of the inputs is solved on a copy of the
//! assembly, thus the window shows the result and the conflicts before the assembly changes.

use super::{
    animation::Animation, definition::saved_draft, id_of, manipulator::Manipulator,
    preview::PREVIEW_COLOR,
};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_gui::{
    GuiCommandState, GuiConstraintDraft, GuiConstraintKind, GuiJointKind, GuiRelationshipAction,
    GuiRelationshipConflict, GuiRelationshipSide, GuiRelationshipWindow,
};
use oblikovati_workspace::DocumentFiles;
use oblikovati_workspace::{RelationshipChange, RelationshipKey, RelationshipRecord};

const PLACE: &str = "Place Constraint";
const EDIT: &str = "Edit Constraint";
const GROUNDED: &str = "A grounded component is selected to move. Do you want to continue?";
const JOINED: &str = "The selected components already have a joint that can be edited to change \
    alignment. Adding another joint may create a conflict. Continue?";

pub(in crate::runtime) type Segments = Vec<[[f64; 3]; 2]>;

/// The open window; with only a waiting change it is the warning of the solver.
#[derive(Default)]
pub(in crate::runtime) struct RelationshipWindow {
    pub(super) assembly: Option<DocumentId>,
    pub(super) editing: Option<RelationshipKey>,
    pub(super) draft: Option<GuiConstraintDraft>,
    pub(super) changes: Vec<RelationshipChange>,
    pub(super) refusal: String,
    pub(super) has_conflict: bool,
    /// The change waits for the answer to the warning.
    pub(super) asks: bool,
    /// The window stays open after the change, as Apply does.
    pub(super) keeps_open: bool,
    /// The button that takes back a change that came from the browser.
    pub(super) undo: Option<&'static str>,
    pub(super) lines: Vec<([f32; 4], Segments)>,
    /// The outlines of the components that move.
    pub(super) preview: Segments,
    pub(super) animation: Animation,
    pub(super) manipulator: Manipulator,
    /// A selection that waits for the answer to a question.
    pub(super) pending: Option<(GuiRelationshipSide, &'static str)>,
}

impl RelationshipWindow {
    /// The name of the undo step.
    fn label(&self) -> &'static str {
        let kind = self.draft.as_ref().map(|draft| draft.kind);
        match (self.editing.is_some(), kind) {
            (false, Some(GuiConstraintKind::Joint(_))) => "Place Joint",
            (true, Some(GuiConstraintKind::Joint(_))) => "Edit Joint",
            (false, _) => PLACE,
            (true, _) => EDIT,
        }
    }

    fn waits_for_origin(&self) -> bool {
        let draft = self.draft.as_ref();
        draft.is_some_and(|draft| draft.joint.replaces_origin)
    }

    fn shown(&self) -> GuiRelationshipWindow {
        let warning = GuiRelationshipConflict {
            count: self.changes.len(),
            undo: self.undo,
        };
        GuiRelationshipWindow {
            editing: self.editing.map(id_of),
            draft: self.draft.clone(),
            can_accept: !self.changes.is_empty() && !self.waits_for_origin(),
            refusal: self.refusal.clone(),
            conflict: self.asks.then_some(warning),
            question: self
                .pending
                .as_ref()
                .map_or("", |(_, text)| *text)
                .to_owned(),
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The commands that open Place Constraint, some of them with a type.
    pub(in crate::runtime) fn try_relationship_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let (kind, solution) = match command {
            "Assembly.Constraint" => (GuiConstraintKind::Mate, 0),
            "Assembly.Flush" => (GuiConstraintKind::Mate, 1),
            "Assembly.Angle" => (GuiConstraintKind::Angle, 0),
            "Assembly.Insert" => (GuiConstraintKind::Insert, 0),
            "Assembly.Tangent" => (GuiConstraintKind::Tangent, 0),
            _ => match joint_kind(command) {
                Some(kind) => (GuiConstraintKind::Joint(kind), 0),
                None => return Ok(false),
            },
        };
        if !self.is_active_kind(DocumentKind::Assembly) {
            return Err(format!("{command}: expected an open assembly in front"));
        }
        let selected = self.selected_model_items().to_vec();
        self.open_relationship_window(
            None,
            GuiConstraintDraft {
                kind,
                solution,
                value: kind.value().map_or("", |(.., text)| text).to_owned(),
                preview: true,
                ..GuiConstraintDraft::default()
            },
        );
        for item in selected.iter().filter(|item| item.contains(':')) {
            self.offer_relationship_item(item)?;
        }
        Ok(true)
    }

    pub(super) fn open_relationship_window(
        &mut self,
        editing: Option<RelationshipKey>,
        mut draft: GuiConstraintDraft,
    ) {
        draft.joint.plays_by_hand = self.frame.plays_joints_by_hand;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.clear_model_items();
        self.frame.relationship = Some(RelationshipWindow {
            assembly: self.workspace.active_document_id(),
            editing,
            draft: Some(draft),
            ..RelationshipWindow::default()
        });
        self.solve_relationship_draft();
    }

    pub(super) fn edit_relationship(&mut self, key: RelationshipKey) -> Result<(), String> {
        let record = self.relationship_record(key)?;
        let mut draft = saved_draft(&record)?;
        let (a, b, third) = match record.clone() {
            RelationshipRecord::Constraint { info, third, .. } => (info.a, info.b, third),
            RelationshipRecord::Joint { info, .. } => (info.a, info.b, None),
        };
        draft.sides[0] = vec![self.saved_side(&a)?];
        draft.sides[1] = vec![self.saved_side(&b)?];
        if let Some(third) = third {
            draft.sides[2] = vec![self.saved_side(&third)?];
        }
        self.read_joint_frames(&record, &mut draft)?;
        self.open_relationship_window(Some(key), draft);
        Ok(())
    }

    /// Place another relationship with the same type, solution, and value.
    pub(super) fn repeat_relationship(&mut self, key: RelationshipKey) -> Result<(), String> {
        if matches!(key, RelationshipKey::Joint(_)) {
            // The next joint has its own type, thus the window finds it from the new origins.
            return self.try_relationship_command("Assembly.Joint").map(drop);
        }
        let saved = saved_draft(&self.relationship_record(key)?)?;
        let draft = GuiConstraintDraft {
            name: String::new(),
            suppressed: false,
            ..saved
        };
        self.open_relationship_window(None, draft);
        Ok(())
    }

    pub(super) fn relationship_record(
        &self,
        key: RelationshipKey,
    ) -> Result<RelationshipRecord, String> {
        let mut records = self.workspace.relationship_records().into_iter();
        let found = records.find(|record| record.key() == key);
        found.ok_or_else(|| format!("{key:?}: expected a relationship of the open assembly"))
    }

    pub(in crate::runtime) fn relationship_action(&mut self, action: &GuiRelationshipAction) {
        let done = match action {
            GuiRelationshipAction::Animate => self.animate_joint(),
            GuiRelationshipAction::Change(draft) => {
                self.frame.plays_joints_by_hand = draft.joint.plays_by_hand;
                if let Some(window) = &mut self.frame.relationship {
                    let new = without_unusable(draft);
                    if let Some(old) = window.draft.replace(new.clone()) {
                        window.manipulator.follow(&old, &new);
                    }
                }
                self.solve_relationship_draft();
                Ok(())
            }
            GuiRelationshipAction::Accept => self.accept_relationship(false),
            GuiRelationshipAction::Apply => self.accept_relationship(true),
            GuiRelationshipAction::Close => {
                let _ = self.escape_relationship();
                Ok(())
            }
            GuiRelationshipAction::Answer(answer) => self.answer_conflict(*answer),
            GuiRelationshipAction::Confirm(accepted) => {
                self.confirm_side(*accepted);
                Ok(())
            }
        };
        if let Err(reason) = done {
            self.status_message = reason;
        }
    }

    /// Escape and Cancel close the window and change nothing; false when no window is open.
    pub(in crate::runtime) fn escape_relationship(&mut self) -> bool {
        if self.frame.relationship.take().is_none() {
            return false;
        }
        self.status_message = "Ready".into();
        true
    }

    pub(in crate::runtime) fn takes_relationship_items(&self) -> bool {
        let front = self.workspace.active_document_id();
        let window = self.frame.relationship.as_ref();
        let window = window.filter(|window| window.assembly == front);
        window.is_some_and(|window| {
            window.draft.is_some() && !window.asks && window.pending.is_none()
        })
    }

    /// A click in the view gives its geometry to the active selection button.
    pub(in crate::runtime) fn pick_relationship_side(&mut self, position: [i32; 2]) {
        if let Err(reason) = self.offer_geometry_at(position) {
            self.status_message = reason;
        }
    }

    /// The second side is on another component than the first one, also when the two are at the
    /// same place. Without another component there, the click means the front one.
    fn offer_geometry_at(&mut self, position: [i32; 2]) -> Result<(), String> {
        let other = self.relationship_draft().and_then(other_component);
        let mut side = self.geometry_at(other, position)?;
        if side.is_none() && other.is_some() {
            side = self.geometry_at(None, position)?;
        }
        side.map_or(Ok(()), |side| self.offer_side(side))
    }

    fn geometry_at(
        &mut self,
        other: Option<u64>,
        position: [i32; 2],
    ) -> Result<Option<GuiRelationshipSide>, String> {
        let mut found = self.joint_corner(other, position)?;
        for kind in self.wanted_geometry() {
            if found.is_none() {
                let item = self.item_beside(other, *kind, position)?;
                found = item.map(|item| self.relationship_side(&item)).transpose()?;
            }
        }
        Ok(found)
    }

    /// An edge is narrower than its faces, thus it has the first chance.
    fn wanted_geometry(&self) -> &'static [SelectorKind] {
        match self.relationship_draft().map(|draft| draft.kind) {
            Some(GuiConstraintKind::Insert) => &[SelectorKind::Edge],
            Some(
                GuiConstraintKind::Mate | GuiConstraintKind::Angle | GuiConstraintKind::Joint(_),
            ) => &[SelectorKind::Edge, SelectorKind::Face],
            _ => &[SelectorKind::Face, SelectorKind::WorkPlane],
        }
    }

    pub(in crate::runtime) fn offer_relationship_item(&mut self, item: &str) -> Result<(), String> {
        let side = self.relationship_side(item)?;
        self.offer_side(side)
    }

    fn offer_side(&mut self, side: GuiRelationshipSide) -> Result<(), String> {
        if self.align_origin(&side)? {
            self.solve_relationship_draft();
            self.animate_alone();
            return Ok(());
        }
        if let Some(text) = self.side_question(&side)? {
            if let Some(window) = &mut self.frame.relationship {
                window.pending = Some((side, text));
            }
            return Ok(());
        }
        self.store_side(side);
        Ok(())
    }

    fn store_side(&mut self, side: GuiRelationshipSide) {
        let window = self.frame.relationship.as_mut();
        if let Some(draft) = window.and_then(|window| window.draft.as_mut()) {
            take_side(draft, side);
        }
        self.solve_relationship_draft();
        self.animate_alone();
    }

    fn confirm_side(&mut self, accepted: bool) {
        let window = self.frame.relationship.as_mut();
        let pending = window.and_then(|window| window.pending.take());
        if let Some((side, _)) = pending.filter(|_| accepted) {
            self.store_side(side);
        }
    }

    /// The first component of a joint moves, thus a grounded one is probably a mistake; so is a
    /// second joint between the same components.
    fn side_question(
        &mut self,
        side: &GuiRelationshipSide,
    ) -> Result<Option<&'static str>, String> {
        let window = self.frame.relationship.as_ref();
        let window = window.filter(|window| window.editing.is_none());
        let Some(draft) = window.and_then(|window| window.draft.as_ref()) else {
            return Ok(None);
        };
        let GuiConstraintKind::Joint(kind) = draft.kind else {
            return Ok(None);
        };
        let first = draft.sides[0].first().map(|first| first.component);
        if draft.active == 0 {
            let asks = kind != GuiJointKind::Automatic && side.component != 0;
            let grounded = asks && self.placed_component(side.component)?.grounded;
            return Ok(grounded.then_some(GROUNDED));
        }
        let pair = first.map(|first| [first, side.component]);
        let joined = pair.is_some_and(|pair| self.has_joint_between(pair));
        Ok(joined.then_some(JOINED))
    }

    fn has_joint_between(&self, [a, b]: [u64; 2]) -> bool {
        let records = self.workspace.relationship_records();
        records.iter().any(|record| match record {
            RelationshipRecord::Joint { info, .. } => {
                let ends = [info.a.occurrence, info.b.occurrence];
                ends == [a, b] || ends == [b, a]
            }
            RelationshipRecord::Constraint { .. } => false,
        })
    }

    fn accept_relationship(&mut self, keeps_open: bool) -> Result<(), String> {
        let Some(window) = &mut self.frame.relationship else {
            return Ok(());
        };
        if window.changes.is_empty() {
            return Err(format!("{}: {}", window.label(), window.refusal));
        }
        window.keeps_open = keeps_open;
        if window.has_conflict {
            window.asks = true;
            return Ok(());
        }
        self.store_relationships()
    }

    pub(super) fn store_relationships(&mut self) -> Result<(), String> {
        let Some(window) = self.frame.relationship.take() else {
            return Ok(());
        };
        let label = window.label();
        for change in &window.changes {
            self.change_relationship(label, change)?;
        }
        self.status_message = "Ready".into();
        self.reopen_after_apply(window);
        Ok(())
    }

    pub(super) fn change_relationship(
        &mut self,
        label: &str,
        change: &RelationshipChange,
    ) -> Result<(), String> {
        let assembly = self.workspace.active_document_id();
        let assembly = assembly.ok_or_else(|| format!("{label}: expected an open assembly"))?;
        let changed = self.workspace.change_relationship(assembly, label, change);
        let _ = changed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(drop)
    }

    pub(in crate::runtime) fn apply_relationship_window(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let window = self.frame.relationship.as_ref();
        let Some(window) = window.filter(|window| window.assembly == front) else {
            return;
        };
        commands.relationship_window = Some(window.shown());
        for (color, lines) in &window.lines {
            self.draw_lines(commands, *color, lines);
        }
        self.draw_lines(commands, PREVIEW_COLOR, &window.preview);
        self.draw_manipulator(commands, &window.manipulator);
    }

    pub(in crate::runtime) fn draw_lines(
        &self,
        commands: &mut GuiCommandState,
        color: [f32; 4],
        lines: &Segments,
    ) {
        let extent = self.frame.pick.extent.unwrap_or_default();
        let pixel = |at: [f64; 3]| self.current_camera.model_pixel(at, extent).ok().flatten();
        for [from, to] in lines {
            if let (Some(from), Some(to)) = (pixel(*from), pixel(*to)) {
                let line = (vec![from, to], color, String::new());
                commands.gizmo_lines.push(line);
            }
        }
    }
}

/// A type that connects edges cannot keep selected faces, and the other way around.
fn without_unusable(draft: &GuiConstraintDraft) -> GuiConstraintDraft {
    let mut draft = draft.clone();
    let unwanted = match draft.kind {
        GuiConstraintKind::Insert => "/face:",
        GuiConstraintKind::Mate | GuiConstraintKind::Angle | GuiConstraintKind::Joint(_) => {
            return draft;
        }
        _ => "/edge:",
    };
    let mut is_changed = false;
    for sides in &mut draft.sides {
        let before = sides.len();
        sides.retain(|side| !side.item.contains(unwanted));
        is_changed |= sides.len() != before;
    }
    let first = draft.sides.iter().position(Vec::is_empty);
    if let Some(first) = first.filter(|_| is_changed) {
        draft.active = first;
    }
    draft
}

fn joint_kind(command: &str) -> Option<GuiJointKind> {
    let name = command.strip_prefix("Assembly.Joint")?;
    if name.is_empty() {
        return Some(GuiJointKind::Automatic);
    }
    let mut kinds = GuiJointKind::ALL.into_iter();
    kinds.find(|kind| kind.label() == name)
}

/// The component of the opposite side, when the active button takes one of the first two sides.
fn other_component(draft: &GuiConstraintDraft) -> Option<u64> {
    let takes_side = draft.active < 2 && draft.joint.aligning.is_none();
    let opposite = draft.sides[1 - draft.active.min(1)].first();
    let component = opposite.filter(|_| takes_side)?.component;
    (component != 0).then_some(component)
}

/// Put a selection into the active button, and go to the next button that needs one.
fn take_side(draft: &mut GuiConstraintDraft, side: GuiRelationshipSide) {
    draft.joint.replaces_origin = false;
    let active = draft.active;
    // The direction of an origin is on the same component as the origin.
    let turns_to = draft.joint.alignment.get_mut(active);
    if let Some(to) = turns_to {
        let _ = to.take_if(|to| to.component != side.component);
    }
    let sides = &mut draft.sides[active];
    let known = sides.iter().position(|own| {
        (own.component, own.entity.as_str()) == (side.component, side.entity.as_str())
    });
    match (draft.multiselect && active == 1, known) {
        (true, Some(index)) => {
            sides.remove(index);
        }
        (true, None) => sides.push(side),
        (false, _) => *sides = vec![side],
    }
    let needed = draft.kind.needed(draft.solution);
    let next = (0..needed).find(|index| draft.sides[*index].is_empty());
    let stays = draft.multiselect && active == 1;
    if let Some(next) = next.filter(|_| !stays) {
        draft.active = next;
    }
}
