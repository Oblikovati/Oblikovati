// SPDX-License-Identifier: GPL-2.0-only
//! Transient prerequisite notice and failed-edit modals for Part Modify Thread (#3918).
use crate::feature_properties::feature_controls::FeatureEditModals;
use imgui::Ui;

pub(super) const NO_FACES_TITLE: &str = "Thread";
pub(super) const NO_FACES_MESSAGE: &str = "Could not find cylindrical or conical faces to thread.";
pub(super) const EDIT_FAILED_TITLE: &str = "Edit Thread Feature Failed";

#[derive(Default)]
pub(super) struct ThreadModals(FeatureEditModals);

pub(super) enum ThreadModalOutcome {
    None,
    CloseThread,
}

impl ThreadModals {
    pub(super) fn reset(&mut self) {
        self.0.reset();
    }

    pub(super) fn show_no_faces(&mut self) {
        self.0.show_notice(NO_FACES_MESSAGE);
    }

    pub(super) fn show_edit_failed(&mut self, message: String) {
        self.0.show_edit_failed(message);
    }

    pub(super) fn any_active(&self) -> bool {
        self.0.any_active()
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> ThreadModalOutcome {
        if self.0.draw(ui, NO_FACES_TITLE, EDIT_FAILED_TITLE) {
            ThreadModalOutcome::CloseThread
        } else {
            ThreadModalOutcome::None
        }
    }
}
