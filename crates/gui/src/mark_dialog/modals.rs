// SPDX-License-Identifier: GPL-2.0-only
//! Transient eligibility tip and failed-edit modals for Part Modify Mark (#3918).
use crate::feature_properties::feature_controls::FeatureEditModals;
use imgui::Ui;

pub(super) const NOTICE_TITLE: &str = "Mark";
pub(super) const MULTI_BODY_MESSAGE: &str =
    "Mark is not supported when multiple solid bodies exist.";
pub(super) const NO_VOLUME_MESSAGE: &str = "Mark failed. The selected component has no volume.";
pub(super) const EDIT_FAILED_TITLE: &str = "Edit Mark Feature Failed";

#[derive(Default)]
pub(super) struct MarkModals(FeatureEditModals);

pub(super) enum MarkModalOutcome {
    None,
    CloseMark,
}

impl MarkModals {
    pub(super) fn reset(&mut self) {
        self.0.reset();
    }

    pub(super) fn show_multi_body(&mut self) {
        self.0.show_notice(MULTI_BODY_MESSAGE);
    }

    pub(super) fn show_no_volume(&mut self) {
        self.0.show_notice(NO_VOLUME_MESSAGE);
    }

    pub(super) fn show_edit_failed(&mut self, message: String) {
        self.0.show_edit_failed(message);
    }

    pub(super) fn any_active(&self) -> bool {
        self.0.any_active()
    }

    pub(super) fn draw(&mut self, ui: &Ui) -> MarkModalOutcome {
        if self.0.draw(ui, NOTICE_TITLE, EDIT_FAILED_TITLE) {
            MarkModalOutcome::CloseMark
        } else {
            MarkModalOutcome::None
        }
    }
}
