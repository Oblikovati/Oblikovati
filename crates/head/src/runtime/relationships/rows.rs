// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the constraints and joints in the Model Browser, and the commands of their menu.

use super::{definition::value_text, id_of, key_of};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::{AssemblyConstraintInfo, JointInfo};
use oblikovati_gui::{GuiBrowserRelationship, GuiRelationshipChoice, GuiRelationshipId};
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
                healthy,
                other_half: None,
            };
            (row, [info.a.occurrence, info.b.occurrence])
        }
        RelationshipRecord::Joint { info, shown } => {
            let row = GuiBrowserRelationship {
                id,
                name: info.name.clone(),
                value: joint_value(info),
                suppressed: info.suppressed,
                shown: *shown,
                healthy,
                other_half: None,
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

fn joint_value(info: &JointInfo) -> String {
    if info.gap == 0.0 {
        return String::new();
    }
    value_text(info.gap, "mm")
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
            GuiRelationshipChoice::Delete => {
                self.change_relationship("Delete", &RelationshipChange::Delete(key))
            }
            GuiRelationshipChoice::OtherHalf(component) => self.select_component(component),
        }
    }

    fn select_component(&mut self, component: u64) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Other Half: expected an open assembly, got none")?;
        let item = format!("occurrence/{component}");
        self.click_row(document.raw(), item, ClickMode::Replace)
    }
}
