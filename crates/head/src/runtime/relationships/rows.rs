// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the constraints and joints in the Model Browser, and the commands of their menu.

use super::{
    definition::value_text,
    id_of, key_of,
    modify::{can_drive, has_motion},
};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::{
    AssemblyConstraintInfo, JointInfo, METHOD_ASSEMBLY_JOINTS_SET_STATE, SetJointStateArgs,
};
use oblikovati_gui::{
    GuiBrowserRelationship, GuiJointGuards, GuiRelationshipChoice, GuiRelationshipId,
};
use oblikovati_workspace::DocumentFiles;
use oblikovati_workspace::{RelationshipChange, RelationshipRecord};

/// The row, and the two components that show it below their names.
pub(in crate::runtime) fn browser_row(
    record: &RelationshipRecord,
) -> (GuiBrowserRelationship, [u64; 2]) {
    let id = id_of(record.key());
    let healthy = record.is_healthy();
    match record {
        RelationshipRecord::Constraint { info, shown, .. } => {
            let value = constraint_value(info);
            let row = GuiBrowserRelationship {
                id,
                name: info.name.clone(),
                value,
                suppressed: info.suppressed,
                shown: *shown,
                moves: has_motion(record),
                drives: can_drive(record),
                healthy,
                other_half: None,
                guards: None,
            };
            (row, [info.a.occurrence, info.b.occurrence])
        }
        RelationshipRecord::Joint { info, shown, .. } => {
            let row = GuiBrowserRelationship {
                id,
                name: info.name.clone(),
                value: joint_value(info),
                suppressed: info.suppressed,
                shown: *shown,
                moves: has_motion(record),
                drives: can_drive(record),
                healthy,
                other_half: None,
                guards: Some(GuiJointGuards {
                    has_motion: info.type_ != "rigid",
                    locked: info.locked,
                    protected: info.protected,
                }),
            };
            (row, [info.a.occurrence, info.b.occurrence])
        }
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
        let key = key_of(id);
        match choice {
            GuiRelationshipChoice::Edit => self.edit_relationship(key),
            GuiRelationshipChoice::Suppress(suppressed) => {
                self.suppress_relationship(key, suppressed)
            }
            GuiRelationshipChoice::Show(shown) => {
                self.change_relationship("Visibility", &RelationshipChange::Show(key, shown))
            }
            GuiRelationshipChoice::Drive => self.open_drive(key),
            GuiRelationshipChoice::Modify => self.open_modify(key),
            GuiRelationshipChoice::Repeat => self.repeat_relationship(key),
            GuiRelationshipChoice::Lock(locked) => self.guard_joint(id, |args| {
                args.locked = Some(Box::new(locked));
            }),
            GuiRelationshipChoice::Protect(protected) => self.guard_joint(id, |args| {
                args.protected = Some(Box::new(protected));
            }),
            GuiRelationshipChoice::Delete => {
                self.change_relationship("Delete", &RelationshipChange::Delete(key))
            }
            GuiRelationshipChoice::OtherHalf(component) => self.select_component(component),
        }
    }

    fn guard_joint(
        &mut self,
        id: GuiRelationshipId,
        change: impl Fn(&mut SetJointStateArgs),
    ) -> Result<(), String> {
        let GuiRelationshipId::Joint(id) = id else {
            return Err(format!(
                "{id:?}: expected a joint, because a constraint has no lock"
            ));
        };
        let mut args = SetJointStateArgs {
            id,
            ..SetJointStateArgs::default()
        };
        change(&mut args);
        let _ = self.call_assembly_wire(METHOD_ASSEMBLY_JOINTS_SET_STATE, &args)?;
        self.sync_display_from_workspace().map(drop)
    }

    fn select_component(&mut self, component: u64) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Other Half: expected an open assembly, got none")?;
        let item = format!("occurrence/{component}");
        self.click_row(document.raw(), item, ClickMode::Replace)
    }
}
