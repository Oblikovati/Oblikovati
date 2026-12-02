// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Merge Edges (#3918).
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
pub use types::{GuiFreeformMergeMode, GuiFreeformMergeSet};

const WINDOW_TITLE: &str = "Merge Edge";

#[derive(Default)]
pub(crate) struct FreeformMergeEdgesDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    active_set: GuiFreeformMergeSet,
    mode: GuiFreeformMergeMode,
    set1_count: usize,
    set2_count: usize,
    presets_shown: bool,
}

impl crate::dockable_window::DockableWindow for FreeformMergeEdgesDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformMergeEdgesDialog,
    WINDOW_TITLE
);

impl FreeformMergeEdgesDialog {
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document?;
        Some(self.active_set.status_prompt())
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.active_set = GuiFreeformMergeSet::Set1;
        self.mode = GuiFreeformMergeMode::ToMiddle;
        self.set1_count = 0;
        self.set2_count = 0;
        self.dock.set_open(true);
    }

    pub(crate) fn close(&mut self, _actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.active_set = GuiFreeformMergeSet::Set1;
            self.mode = GuiFreeformMergeMode::ToMiddle;
            self.set1_count = 0;
            self.set2_count = 0;
            self.dock.set_open(false);
        }
    }

    fn draw_edge_sets(&mut self, ui: &Ui) {
        crate::feature_properties::feature_controls::draw_two_way_toggle(
            ui,
            &mut self.active_set,
            ("Set 1##ff-merge-set-1", GuiFreeformMergeSet::Set1),
            ("Set 2##ff-merge-set-2", GuiFreeformMergeSet::Set2),
        );
        ui.text(format!(
            "Set 1: {}  |  Set 2: {}",
            selection_summary(self.set1_count),
            selection_summary(self.set2_count),
        ));
    }

    fn draw_mode_section(&mut self, ui: &Ui) {
        ui.text(format!("Mode: {}", self.mode.label()));
        crate::feature_properties::feature_controls::draw_two_way_toggle(
            ui,
            &mut self.mode,
            ("To Edge##ff-merge-mode-edge", GuiFreeformMergeMode::ToEdge),
            (
                "To Middle##ff-merge-mode-middle",
                GuiFreeformMergeMode::ToMiddle,
            ),
        );
    }
}

fn selection_summary(count: usize) -> String {
    if count == 0 {
        "Empty".to_string()
    } else {
        format!("{count} selected")
    }
}

fn draw_footer(ui: &Ui, ok_enabled: bool) -> (bool, bool) {
    let avail = ui.content_region_avail()[0].max(120.0);
    let btn_w = ((avail - 6.0) * 0.5).floor().max(56.0);
    let ok = {
        let _disabled = ui.begin_disabled(!ok_enabled);
        widget_abi::button(ui, "OK", [btn_w, 24.0])
    };
    ui.same_line_with_spacing(0.0, 6.0);
    let cancel = widget_abi::button(ui, "Cancel", [btn_w, 24.0]);
    (ok && ok_enabled, cancel)
}

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    FreeformMergeEdgesDialog,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        if this.document != state.document || state.authoring != GuiAuthoringContext::Freeform {
            this.close(actions);
            return;
        }
        let height = 248.0_f32.min((area.bottom - area.top) - 12.0).max(204.0);
        widget_abi::fit_viewport_properties(ui, WINDOW_TITLE, area, [264.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        let mut accepted = false;
        let mut cancelled = false;
        let ok_enabled = this.set1_count > 0 && this.set2_count > 0;

        FreeformMergeEdgesDialog::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                WINDOW_TITLE,
                "##freeform-merge-edges-adv",
                &mut this.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            this.draw_edge_sets(ui);
            ui.separator();
            this.draw_mode_section(ui);
            ui.separator();
            let (ok_clicked, cancel_clicked) = draw_footer(ui, ok_enabled);
            accepted = ok_clicked;
            cancelled = cancel_clicked;
        });

        if accepted || cancelled || !open {
            this.close(actions);
        }
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GuiFreeformAction;

    fn freeform_state() -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn opens_with_to_middle_set1_and_updates_status_prompt_for_set2() {
        let mut dialog = FreeformMergeEdgesDialog::default();
        assert_eq!(dialog.status_prompt(), None);

        let state = freeform_state();
        dialog.open(&state);
        assert_eq!(dialog.mode, GuiFreeformMergeMode::ToMiddle);
        assert_eq!(dialog.active_set, GuiFreeformMergeSet::Set1);
        assert_eq!(dialog.status_prompt(), Some("Select edges for Set 1"));

        dialog.mode = GuiFreeformMergeMode::ToEdge;
        dialog.active_set = GuiFreeformMergeSet::Set2;
        assert_eq!(dialog.mode.label(), "To Edge");
        assert_eq!(dialog.status_prompt(), Some("Select edges for Set 2"));

        dialog.mode = GuiFreeformMergeMode::ToMiddle;
        assert_eq!(dialog.mode.label(), "To Middle");

        let mut actions = Vec::new();
        dialog.close(&mut actions);
        assert_eq!(dialog.status_prompt(), None);
        assert!(actions.is_empty());
    }

    #[test]
    fn open_merge_edges_requires_freeform_authoring_context() {
        let mut state = freeform_state();
        assert!(GuiFreeformAction::OpenMergeEdges.enabled(&state));

        state.authoring = GuiAuthoringContext::Part;
        assert!(!GuiFreeformAction::OpenMergeEdges.enabled(&state));

        state.authoring = GuiAuthoringContext::Freeform;
        state.transaction_open = true;
        assert!(!GuiFreeformAction::OpenMergeEdges.enabled(&state));
    }
}
