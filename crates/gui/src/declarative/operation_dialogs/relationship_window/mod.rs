// SPDX-License-Identifier: GPL-2.0-only
//! Place Constraint, Place Joint, and the Edit windows of both (#4433). The host owns the inputs,
//! because a click in the view or in the browser changes them too.

mod conflict;
mod controls;
mod joint;
mod limits;
mod types;

pub use types::{
    GuiConflictAnswer, GuiConstraintDraft, GuiConstraintKind, GuiConstraintTab, GuiConstraintValue,
    GuiJointInputs, GuiJointKind, GuiJointRange, GuiRelationshipAction, GuiRelationshipConflict,
    GuiRelationshipSide, GuiRelationshipWindow,
};

use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const PLACE: &str = "Place Constraint";
const EDIT: &str = "Edit Constraint";
const PLACE_JOINT: &str = "Place Joint";
const EDIT_JOINT: &str = "Edit Joint";
const POSITION: [f32; 2] = [420., 190.];
const COMPACT: [f32; 2] = [440., 330.];
const EXPANDED: [f32; 2] = [440., 540.];

/// Presentation-owned lifecycle of the window; the host owns the inputs.
#[derive(Default)]
pub(crate) struct RelationshipWindowUi {
    dock: DockableState,
}

impl DockableWindow for RelationshipWindowUi {}

impl RelationshipWindowUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(PLACE, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        let window = state.relationship_window.as_ref();
        self.dock
            .set_open(window.is_some_and(|window| window.draft.is_some()));
    }

    pub(crate) fn draw(&self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let Some(window) = &state.relationship_window else {
            return;
        };
        let mut asked = Vec::new();
        match &window.conflict {
            Some(warning) => conflict::draw(ui, *warning, &mut asked),
            None => Self::constraint_window(ui, window, &mut asked),
        }
        actions.extend(asked.into_iter().map(GuiShellAction::Relationship));
    }

    fn constraint_window(
        ui: &Ui,
        window: &GuiRelationshipWindow,
        asked: &mut Vec<GuiRelationshipAction>,
    ) {
        let Some(shown) = &window.draft else {
            return;
        };
        let is_joint = matches!(shown.kind, GuiConstraintKind::Joint(_));
        let title = match (window.editing.is_some(), is_joint) {
            (false, false) => PLACE,
            (true, false) => EDIT,
            (false, true) => PLACE_JOINT,
            (true, true) => EDIT_JOINT,
        };
        let tall = shown.expanded || (is_joint && shown.joint.shows_limits);
        let size = if tall { EXPANDED } else { COMPACT };
        Self::fit_dockable(ui, PLACE, POSITION, size);
        let mut draft = shown.clone();
        let mut open = true;
        let caption = format!("{title}###{PLACE}");
        Self::dockable_window(ui, &caption, &mut open).build(|| {
            crate::accessibility::record_dialog(ui, title);
            match draft.kind {
                GuiConstraintKind::Joint(kind) => {
                    joint::draw(ui, kind, window.can_accept, &mut draft);
                }
                _ => controls::draw(ui, window, &mut draft),
            }
            if !window.refusal.is_empty() {
                ui.plain_text_wrapped(&window.refusal);
            }
            footer(ui, window, &mut draft, asked);
            if draft.expanded {
                limits::draw(ui, &mut draft);
            }
        });
        if draft != *shown {
            asked.insert(0, GuiRelationshipAction::Change(Box::new(draft)));
        }
        if !open {
            asked.push(GuiRelationshipAction::Close);
        }
        if !window.question.is_empty() {
            joint::question(ui, &window.question, asked);
        }
    }
}

fn footer(
    ui: &Ui,
    window: &GuiRelationshipWindow,
    draft: &mut GuiConstraintDraft,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    ui.separator();
    if command(ui, "OK", window.can_accept) {
        asked.push(GuiRelationshipAction::Accept);
    }
    ui.same_line();
    if command(ui, "Cancel", true) {
        asked.push(GuiRelationshipAction::Close);
    }
    if window.editing.is_none() {
        ui.same_line();
        if command(ui, "Apply", window.can_accept) {
            asked.push(GuiRelationshipAction::Apply);
        }
    }
    if matches!(draft.kind, GuiConstraintKind::Joint(_)) {
        return;
    }
    ui.same_line();
    if command(ui, if draft.expanded { "<<" } else { ">>" }, true) {
        draft.expanded = !draft.expanded;
    }
}

/// A button that the accessibility tree has with its enabled state.
fn command(ui: &Ui, label: &str, enabled: bool) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    crate::widget_abi::button(ui, label, [0.; 2])
}
