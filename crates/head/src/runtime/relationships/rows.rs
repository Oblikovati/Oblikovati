// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the constraints and joints in the Model Browser, and the commands of their menu.

use super::{
    definition::value_text,
    id_of, key_of,
    modify::{can_drive, has_motion},
};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::{AssemblyConstraintInfo, JointInfo};
use oblikovati_gui::{
    GuiBrowserRelationship, GuiJointGuards, GuiRelationshipChoice, GuiRelationshipId,
};
use oblikovati_workspace::DocumentFiles;
use oblikovati_workspace::{RelationshipChange, RelationshipKey, RelationshipRecord};

const UNDO: &str = "Undo this operation";

/// The row, and the two components that show it below their names.
pub(in crate::runtime) fn browser_row(
    record: &RelationshipRecord,
) -> (GuiBrowserRelationship, [u64; 2]) {
    match record {
        RelationshipRecord::Constraint {
            info,
            shown,
            lock_rotation,
            ..
        } => {
            let row = GuiBrowserRelationship {
                value: constraint_value(info),
                lock_rotation: (info.type_ == "insert").then_some(*lock_rotation),
                ..named_row(record, &info.name, [info.suppressed, *shown])
            };
            (row, [info.a.occurrence, info.b.occurrence])
        }
        RelationshipRecord::Joint { info, shown, .. } => joint_browser_row(record, info, *shown),
    }
}

fn joint_browser_row(
    record: &RelationshipRecord,
    info: &JointInfo,
    shown: bool,
) -> (GuiBrowserRelationship, [u64; 2]) {
    let guards = GuiJointGuards {
        has_motion: info.type_ != "rigid",
        locked: info.locked,
        protected: info.protected,
    };
    let row = GuiBrowserRelationship {
        value: joint_value(info),
        guards: Some(guards),
        ..named_row(record, &info.name, [info.suppressed, shown])
    };
    (row, [info.a.occurrence, info.b.occurrence])
}

/// What the rows of a constraint and of a joint have in common.
fn named_row(
    record: &RelationshipRecord,
    name: &str,
    [suppressed, shown]: [bool; 2],
) -> GuiBrowserRelationship {
    GuiBrowserRelationship {
        id: id_of(record.key()),
        name: name.to_owned(),
        value: String::new(),
        suppressed,
        shown,
        moves: has_motion(record),
        drives: can_drive(record),
        healthy: record.is_healthy(),
        other_half: None,
        guards: None,
        lock_rotation: None,
    }
}

/// A constraint that can move between limits shows it behind its value.
fn constraint_value(info: &AssemblyConstraintInfo) -> String {
    let unit = match info.type_.as_str() {
        "mate" | "flush" | "tangent" | "insert" | "rotateTranslate" => "mm",
        "angle" => "deg",
        "rotateRotate" => "ul",
        _ => return String::new(),
    };
    let limits = info.limits.as_deref();
    let is_free = limits.is_some_and(|limits| limits.has_min || limits.has_max);
    let mark = if is_free { " (+/-)" } else { "" };
    format!("{}{mark}", value_text(info.value, unit))
}

/// The gap, and the mark of a joint that moves between limits.
fn joint_value(info: &JointInfo) -> String {
    let limits = info.limits.as_deref().cloned().unwrap_or_default();
    let turns = limits.has_angular_min || limits.has_angular_max;
    let is_limited = turns || limits.has_linear_min || limits.has_linear_max;
    let mark = if is_limited { "(+/-)" } else { "" };
    let gap = match info.gap == 0.0 {
        true => String::new(),
        false => value_text(info.gap, "mm"),
    };
    format!("{gap} {mark}").trim().to_owned()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn relationship_choice(
        &mut self,
        id: GuiRelationshipId,
        choice: GuiRelationshipChoice,
    ) -> Result<(), String> {
        use GuiRelationshipChoice as C;
        let key = key_of(id);
        match choice {
            C::Edit => self.edit_relationship(key),
            C::Drive => self.open_drive(key),
            C::Modify => self.open_modify(key),
            C::Repeat => self.repeat_relationship(key),
            C::Diagnose => self.open_diagnose(),
            C::Recover => self.open_recover(key),
            C::OtherHalf(c) => self.select_component(c),
            other => self.relationship_mutation(key, other),
        }
    }

    fn relationship_mutation(
        &mut self,
        key: RelationshipKey,
        choice: GuiRelationshipChoice,
    ) -> Result<(), String> {
        use GuiRelationshipChoice as C;
        match choice {
            C::Suppress(s) => self.suppress_relationship(key, s),
            C::Show(s) => self.show_relationship(key, s),
            C::Lock(l) => self.guard_joint("Lock", key, [Some(l), None]),
            C::Protect(on) => self.guard_joint("Protect", key, [None, Some(on)]),
            C::LockRotation(l) => self.lock_rotation(key, l),
            C::Delete => self.change_relationship("Delete", &RelationshipChange::Delete(key)),
            _ => Ok(()),
        }
    }

    fn open_diagnose(&mut self) -> Result<(), String> {
        self.open_conflict_analysis();
        Ok(())
    }

    fn lock_rotation(&mut self, key: RelationshipKey, locked: bool) -> Result<(), String> {
        let change = RelationshipChange::LockRotation(key, locked);
        self.change_relationship("Lock Rotation", &change)
    }

    fn show_relationship(&mut self, key: RelationshipKey, shown: bool) -> Result<(), String> {
        self.change_relationship("Visibility", &RelationshipChange::Show(key, shown))
    }

    /// Lock or protect a joint, or take one of the two back.
    fn guard_joint(
        &mut self,
        label: &'static str,
        key: RelationshipKey,
        guards: [Option<bool>; 2],
    ) -> Result<(), String> {
        self.change_or_ask(label, RelationshipChange::Guard(key, guards), UNDO)
    }

    fn select_component(&mut self, component: u64) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Other Half: expected an open assembly, got none")?;
        let item = format!("occurrence/{component}");
        self.click_row(document.raw(), item, ClickMode::Replace)
    }
}
