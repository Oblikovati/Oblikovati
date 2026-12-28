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
    GuiJointInputs, GuiJointKind, GuiJointRange, GuiRecoverWindow, GuiRelationshipAction,
    GuiRelationshipConflict, GuiRelationshipSide, GuiRelationshipWindow,
};

use super::modal_frame::{ModalFrame, withdraw};
use super::rows::button;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{ContentSize, DockableWindow, retitled};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const PLACE: &str = "Place Constraint";
const EDIT: &str = "Edit Constraint";
const PLACE_JOINT: &str = "Place Joint";
const EDIT_JOINT: &str = "Edit Joint";
const POSITION: [f32; 2] = [420., 190.];
const COMPACT: [f32; 2] = [440., 380.];
const EXPANDED: [f32; 2] = [440., 540.];

/// Presentation-owned lifecycle of the window; the host owns the inputs.
#[derive(Default)]
pub(crate) struct RelationshipWindowUi {
    dock: DockableState,
    size: ContentSize,
}

impl DockableWindow for RelationshipWindowUi {}

impl RelationshipWindowUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(PLACE, PLACE), &self.dock)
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
        if let Some(warning) = &window.conflict {
            conflict::draw(ui, *warning, &mut asked);
        } else if let Some(recover) = &window.recover {
            conflict::draw_recover(ui, recover, &mut asked);
        } else {
            withdraw(ui, "Recover");
            self.constraint_window(ui, window, &mut asked);
        }
        actions.extend(asked.into_iter().map(GuiShellAction::Relationship));
    }

    fn constraint_window(
        &self,
        ui: &Ui,
        window: &GuiRelationshipWindow,
        asked: &mut Vec<GuiRelationshipAction>,
    ) {
        let Some(shown) = &window.draft else { return };
        let (title, size) = title_and_size(window, shown);
        let caption = retitled(title, PLACE);
        Self::fit_dockable(ui, &caption, POSITION, size);
        let (mut draft, mut open) = (shown.clone(), true);
        Self::dockable_window(ui, &caption, &mut open)
            .sized_for(&self.size, size)
            .build(|| {
                crate::accessibility::record_dialog(ui, title);
                contents(ui, window, &mut draft, asked);
            });
        finish_constraint_window(ui, window, shown, draft, open, asked);
    }
}

fn finish_constraint_window(
    ui: &Ui,
    window: &GuiRelationshipWindow,
    shown: &GuiConstraintDraft,
    draft: GuiConstraintDraft,
    open: bool,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    if draft != *shown {
        asked.insert(0, GuiRelationshipAction::Change(Box::new(draft)));
    }
    if !open {
        asked.push(GuiRelationshipAction::Close);
    }
    draw_follow_ups(ui, window, asked);
}

fn draw_follow_ups(
    ui: &Ui,
    window: &GuiRelationshipWindow,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    if !window.question.is_empty() {
        joint::question(ui, &window.question, asked);
    }
    if !window.range_warning.is_empty() {
        range_warning(ui, &window.range_warning, asked);
    } else {
        withdraw(ui, "Expression Warning");
    }
}

fn range_warning(ui: &Ui, text: &str, asked: &mut Vec<GuiRelationshipAction>) {
    const TITLE: &str = "Expression Warning";
    let modal = ModalFrame {
        title: TITLE,
        size: [420., 140.],
        is_new: true,
    };
    let done = modal.draw(ui, || {
        ui.plain_text_wrapped(text);
        ui.spacing();
        button(ui, "OK", true).then_some(())
    });
    if done.is_some() {
        asked.push(GuiRelationshipAction::DismissWarning);
    }
}

fn title_and_size(
    window: &GuiRelationshipWindow,
    shown: &GuiConstraintDraft,
) -> (&'static str, [f32; 2]) {
    let is_joint = matches!(shown.kind, GuiConstraintKind::Joint(_));
    let title = match (window.editing.is_some(), is_joint) {
        (false, false) => PLACE,
        (true, false) => EDIT,
        (false, true) => PLACE_JOINT,
        (true, true) => EDIT_JOINT,
    };
    let tall = shown.expanded || (is_joint && shown.joint.shows_limits);
    (title, if tall { EXPANDED } else { COMPACT })
}

fn contents(
    ui: &Ui,
    window: &GuiRelationshipWindow,
    draft: &mut GuiConstraintDraft,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    match draft.kind {
        GuiConstraintKind::Joint(kind) => joint::draw(ui, kind, draft, asked),
        _ => controls::draw(ui, window, draft),
    }
    if !window.refusal.is_empty() {
        ui.colored_text(crate::theme::error_accent(ui), &window.refusal);
    }
    footer(ui, window, draft, asked);
    if draft.expanded {
        limits::draw(ui, draft);
    }
}

fn footer(
    ui: &Ui,
    window: &GuiRelationshipWindow,
    draft: &mut GuiConstraintDraft,
    asked: &mut Vec<GuiRelationshipAction>,
) {
    ui.separator();
    footer_actions(ui, window, asked);
    if matches!(draft.kind, GuiConstraintKind::Joint(_)) {
        return;
    }
    ui.same_line();
    if button(ui, if draft.expanded { "<<" } else { ">>" }, true) {
        draft.expanded = !draft.expanded;
    }
}

fn footer_actions(ui: &Ui, window: &GuiRelationshipWindow, asked: &mut Vec<GuiRelationshipAction>) {
    if button(ui, "OK", window.can_accept) {
        asked.push(GuiRelationshipAction::Accept);
    }
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiRelationshipAction::Close);
    }
    if window.editing.is_none() {
        ui.same_line();
        if button(ui, "Apply", window.can_accept) {
            asked.push(GuiRelationshipAction::Apply);
        }
    }
}
