// SPDX-License-Identifier: GPL-2.0-only
//! The constraints of an assembly in the window: their rows in the browser, Place Constraint, Edit
//! Constraint, and the warning of the solver (#4433).

mod analysis;
mod animation;
mod answer;
mod definition;
mod drive;
mod joint_inputs;
mod manipulator;
mod modify;
mod preview;
mod rows;
mod sides;
mod window;

pub(super) use analysis::ConflictAnalysis;
pub(super) use definition::value_text;
pub(super) use drive::Motion;
pub(super) use rows::browser_row;
pub(super) use window::RelationshipWindow;

use oblikovati_gui::GuiRelationshipId;
use oblikovati_workspace::RelationshipKey;

const fn key_of(id: GuiRelationshipId) -> RelationshipKey {
    match id {
        GuiRelationshipId::Constraint(id) => RelationshipKey::Constraint(id),
        GuiRelationshipId::Joint(id) => RelationshipKey::Joint(id),
    }
}

const fn id_of(key: RelationshipKey) -> GuiRelationshipId {
    match key {
        RelationshipKey::Constraint(id) => GuiRelationshipId::Constraint(id),
        RelationshipKey::Joint(id) => GuiRelationshipId::Joint(id),
    }
}
