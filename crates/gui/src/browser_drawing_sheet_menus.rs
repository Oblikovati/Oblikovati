// SPDX-License-Identifier: GPL-2.0-only
//! Context menu actions for drawing sheets in the model browser.
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::drawing::GuiDrawingDocument as DrawingDocument;
use crate::{GuiDrawingSheetAction, GuiShellAction};
use imgui::Ui;

pub(super) fn push_sheet(actions: &mut Vec<GuiShellAction>, act: GuiDrawingSheetAction) {
    actions.push(GuiShellAction::DrawingSheet(act));
}

pub(super) struct SheetMenuCtx<'a> {
    ui: &'a Ui,
    drawing: u64,
    doc: &'a DrawingDocument,
    sheet_index: usize,
}

impl<'a> SheetMenuCtx<'a> {
    pub(super) fn new(
        ui: &'a Ui,
        drawing: u64,
        doc: &'a DrawingDocument,
        sheet_index: usize,
    ) -> Self {
        Self {
            ui,
            drawing,
            doc,
            sheet_index,
        }
    }

    pub(super) fn draw(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        self.edit_items(view, actions);
        self.ui.separator();
        self.nav_items(actions);
        self.ui.separator();
        self.view_items(actions);
        self.ui.separator();
        sheet_expand_items(self.ui, view);
    }

    fn item(
        &self,
        label: &str,
        enabled: bool,
        act: GuiDrawingSheetAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if crate::accessibility::menu_item_enabled(self.ui, label, enabled) {
            push_sheet(actions, act);
        }
    }

    fn edit_items(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
        let (drawing, sheet_index) = (self.drawing, self.sheet_index);
        let has = self.doc.sheets().get(sheet_index).is_some();
        if crate::accessibility::menu_item(self.ui, "Copy") && has {
            view.copied_drawing_sheet = true;
            push_sheet(
                actions,
                GuiDrawingSheetAction::CopySheet {
                    drawing,
                    sheet_index,
                },
            );
        }
        let del = GuiDrawingSheetAction::DeleteSheet {
            drawing,
            sheet_index,
        };
        self.item("Delete", self.doc.sheets().len() > 1, del, actions);
    }

    fn nav_items(&self, actions: &mut Vec<GuiShellAction>) {
        let (drawing, sheet_index) = (self.drawing, self.sheet_index);
        let (count, active) = (self.doc.sheets().len(), self.doc.active_sheet());
        let prev = GuiDrawingSheetAction::PreviousSheet { drawing };
        self.shortcut_item("Previous Sheet", "Ctrl+Page Up", active > 0, prev, actions);
        let next = GuiDrawingSheetAction::NextSheet { drawing };
        self.shortcut_item(
            "Next Sheet",
            "Ctrl+Page Down",
            active + 1 < count,
            next,
            actions,
        );
        let act = GuiDrawingSheetAction::Activate {
            drawing,
            sheet_index,
        };
        self.item("Activate", sheet_index != active, act, actions);
    }

    fn shortcut_item(
        &self,
        label: &str,
        shortcut: &str,
        enabled: bool,
        act: GuiDrawingSheetAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if crate::accessibility::menu_item_shortcut(self.ui, label, shortcut, enabled) {
            push_sheet(actions, act);
        }
    }

    fn view_items(&self, actions: &mut Vec<GuiShellAction>) {
        let (drawing, sheet_index) = (self.drawing, self.sheet_index);
        if crate::accessibility::menu_item(self.ui, "Base View") {
            actions.push(GuiShellAction::Command("Drawing.BaseView"));
        }
        let fmt = GuiDrawingSheetAction::CreateFormat {
            drawing,
            sheet_index,
        };
        self.item("Create Sheet Format", true, fmt, actions);
        let edit = GuiDrawingSheetAction::EditSheet {
            drawing,
            sheet_index,
        };
        self.item("Edit Sheet", true, edit, actions);
    }
}

pub(super) fn sheet_expand_items(ui: &Ui, view: &mut BrowserView) {
    if crate::accessibility::menu_item(ui, "Expand All Children") {
        view.set_expansion(true);
    }
    if crate::accessibility::menu_item(ui, "Collapse All Children") {
        view.set_expansion(false);
    }
}
