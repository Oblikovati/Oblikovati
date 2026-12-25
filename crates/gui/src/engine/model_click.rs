// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::declarative::operation_dialogs::OperationWindow;
impl GuiFrameEngine {
    /// Check whether a model click must resolve a ribbon expansion; example: `engine.has_pending_ribbon_model_pick()`.
    pub fn has_pending_ribbon_model_pick(&self) -> bool {
        self.ribbon.panels.has_pending_model_pick()
    }

    /// The key tips of the ribbon wait for a letter; example: `engine.ribbon_key_tips_shown()`.
    pub fn ribbon_key_tips_shown(&self) -> bool {
        self.ribbon.tips.active()
    }

    /// The owner took a press in the view, thus the ribbon did not get it. A press beside the
    /// open commands closes them; example: `engine.note_view_press()` after a face pick.
    pub fn note_view_press(&mut self) {
        // The commands that a person opened with the keys stay until the keys close them.
        if self.ribbon.tips.active() {
            return;
        }
        self.ribbon.panels.close_unpinned_additional();
        self.ribbon.display.temporary = None;
    }

    /// Resolve a deferred ribbon click from the owner's model pick; example: `engine.resolve_ribbon_model_pick(true)`.
    pub fn resolve_ribbon_model_pick(&mut self, face: bool) {
        if self.ribbon.panels.resolve_model_pick(face) && !face {
            self.ribbon.tips.dismiss();
        }
    }
}

pub(super) fn take_utility_panel_actions(
    panels: (
        &mut crate::application::document_metadata::MetadataEditor,
        &mut crate::history_browser::HistoryBrowser,
        &mut crate::selection_filter::SelectionFilterPanel,
    ),
    commands: &GuiCommandState,
    selected: &mut Vec<GuiShellAction>,
) -> Option<OperationWindow> {
    let (metadata, history_browser, selection_filter) = panels;
    let mut opened = None;
    selected.retain(|action| match action {
        GuiShellAction::OpenInferenceScope => {
            opened = Some(OperationWindow::InferenceScope);
            false
        }
        GuiShellAction::OpenPreciseInput => {
            opened = Some(OperationWindow::PreciseInput);
            false
        }
        GuiShellAction::OpenIProperties => {
            metadata.open(commands);
            false
        }
        GuiShellAction::OpenHistoryBrowser => {
            history_browser.open();
            false
        }
        GuiShellAction::OpenSelectionFilter => {
            selection_filter.open();
            false
        }
        _ => true,
    });
    opened
}

impl crate::ribbon::DocumentRibbon {
    pub(crate) fn cancel_unrouted_model_pick(&mut self, actions: &[GuiShellAction]) -> bool {
        if actions
            .iter()
            .any(|action| matches!(action, GuiShellAction::ClickModel { .. }))
        {
            return false;
        }
        if !self.panels.resolve_model_pick(false) {
            return false;
        }
        self.tips.dismiss();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumed_click_cannot_transfer_to_the_next_model_click() {
        let mut ribbon = crate::ribbon::DocumentRibbon::default();
        ribbon.panels.begin_model_pick();
        assert!(ribbon.cancel_unrouted_model_pick(&[]));
        assert!(!ribbon.panels.has_pending_model_pick());
        let click = GuiShellAction::ClickModel {
            document: 1,
            pixel: [7, 9],
            toggle: false,
            extrude_profile: None,
        };
        assert!(!ribbon.cancel_unrouted_model_pick(&[click]));
        assert!(!ribbon.panels.has_pending_model_pick());
    }
}
