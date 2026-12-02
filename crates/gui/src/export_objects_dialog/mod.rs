// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Export Objects dialog for Part Author Export Objects (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use std::collections::BTreeSet;
pub use types::{
    GuiExportObjectCategory, GuiExportObjectItem, GuiExportObjectsAction, GuiExportObjectsSort,
    GuiExportObjectsState,
};

#[derive(Default)]
pub(crate) struct ExportObjectsDialog {
    pub(super) dock: crate::dockable_lifecycle::DockableState,
    pub(super) document: Option<u64>,
    pub(super) sort: GuiExportObjectsSort,
    pub(super) selected_key: Option<String>,
    pub(super) expanded_categories: BTreeSet<GuiExportObjectCategory>,
    presets_shown: bool,
}

impl crate::dockable_window::DockableWindow for ExportObjectsDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    ExportObjectsDialog,
    "Export Objects"
);

impl ExportObjectsDialog {
    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.document = state.document;
        self.sort = GuiExportObjectsSort::Default;
        self.selected_key = None;
        self.expanded_categories.clear();
        self.dock.set_open(self.document.is_some());
        if self.document.is_some() {
            actions.push(GuiShellAction::ExportObjects(GuiExportObjectsAction::Open));
        }
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_some()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close(actions);
        }
    }
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    ExportObjectsDialog,
    GuiShellAction::ExportObjects(GuiExportObjectsAction::Cancel,),
    |this| {
        this.selected_key = None;
    }
);

crate::feature_properties::part_dialog_macros::impl_part_panel!(
    ExportObjectsDialog,
    sync: synchronize,
    |this, ui, state, ctx, actions| {
        let (area, icons) = ctx;
        let height = 430.0_f32.min((area.bottom - area.top) - 16.0).max(300.0);
        widget_abi::fit_viewport_properties(ui, "Export Objects", area, [340.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        ExportObjectsDialog::dockable_window(ui, "Export Objects", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let _ = draw_properties_header(
                ui,
                icons,
                "Export Objects",
                "##export-objects-adv",
                &mut this.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            this.draw_sort_selector(ui);
            ui.separator();
            this.draw_object_tree(ui, state, actions);
            ui.separator();
            this.draw_status_buttons(ui, actions);
            ui.separator();
            this.draw_footer(ui, state, actions);
        });
        if !open {
            this.close(actions);
        }
    }
);
