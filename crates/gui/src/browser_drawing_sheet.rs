// SPDX-License-Identifier: GPL-2.0-only
//! Drawing browser sheet-branch rendering, context menus, double-click activation, and root paste menu.
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::browser::{browser_art, drawing_tree};
use crate::declarative::view_models::drawing::GuiDrawingDocument as DrawingDocument;
use crate::declarative::{drawing_table_rows::DrawingTableRow, drawing_view_rows::DrawingViewRows};
use crate::{GuiCommandState, GuiDrawingSheetAction, GuiShellAction};
use imgui::{MouseButton, StyleColor, TreeNodeToken, Ui};

const DRAWING_ROOT_MENU: &str = "##drawing-root-menu";

pub(crate) struct DrawingBranchCtx<'a> {
    pub(crate) ui: &'a Ui,
    pub(crate) state: &'a GuiCommandState,
    pub(crate) drawing: Option<&'a DrawingDocument>,
    pub(crate) expansion: Option<bool>,
}

impl<'a> DrawingBranchCtx<'a> {
    pub(crate) fn draw_branch(
        &self,
        branch: usize,
        label: &str,
        rows: &[String],
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let (ui, st, dr, exp) = (self.ui, self.state, self.drawing, self.expansion);
        if let Some(_node) = sheet_branch_node(ui, st, dr, branch, label, exp, view, actions) {
            self.draw_branch_rows(branch, rows, view, actions);
        }
    }

    fn draw_branch_rows(
        &self,
        branch: usize,
        rows: &[String],
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let guide_x = (self.ui.cursor_screen_pos()[0] - 8.).floor() + 0.5;
        let guide_top = self.ui.cursor_screen_pos()[1];
        for (row, name) in rows.iter().enumerate() {
            self.draw_row((branch, row), name, view, actions);
        }
        draw_branch_guide(self.ui, guide_x, guide_top);
    }

    fn draw_row(
        &self,
        pos: (usize, usize),
        name: &str,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let raw_name = name.split(" (").next().unwrap_or(name);
        if self.try_draw_view_row(pos.0, (name, raw_name), view, actions)
            || self.try_draw_table_row(pos.0, name, view, actions)
        {
            return;
        }
        self.draw_leaf_row(pos, (name, raw_name), view, actions);
    }

    fn try_draw_view_row(
        &self,
        branch: usize,
        (name, raw): (&str, &str),
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let Some((sheet, shown)) = drawing_tree::view_at_row(self.drawing, branch, raw) else {
            return false;
        };
        let (ui, drawing, expansion) = (self.ui, self.state.document, self.expansion);
        DrawingViewRows {
            ui,
            sheet,
            drawing,
            expansion,
        }
        .show((shown, name), view, actions);
        true
    }

    fn try_draw_table_row(
        &self,
        branch: usize,
        name: &str,
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let Some(table) = drawing_tree::table_at_row(self.drawing, branch, name) else {
            return false;
        };
        let row = DrawingTableRow {
            ui: self.ui,
            drawing: self.state.document,
            selected: self.state.sheet_tool.table.as_ref(),
            table,
        };
        row.show(name, view, actions);
        true
    }

    fn draw_leaf_row(
        &self,
        pos: (usize, usize),
        names: (&str, &str),
        view: &mut BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let selected = view.selected_row == Some(pos);
        let chosen = if names.0 == drawing_tree::SHEET_TITLE_BLOCK {
            drawing_tree::title_block_row(self.ui, self.expansion, selected, view)
        } else {
            self.draw_format_row(pos, names, selected, view, actions)
        };
        if chosen {
            view.selected_drawing_view = None;
            view.selected_drawing_item = None;
            view.selected_row = Some(pos);
        }
    }

    fn draw_format_row(
        &self,
        pos: (usize, usize),
        (name, raw): (&str, &str),
        selected: bool,
        view: &BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let label = format!("     {name}###draw-row-{}-{}", pos.0, pos.1);
        let clicked = self.ui.choice_row_config(label).selected(selected).build();
        let role = crate::GuiAccessibleRole::TreeItem;
        crate::accessibility::record_last_item_checked(self.ui, role, raw, true, Some(selected));
        self.draw_format_row_tail(pos, name, view, actions);
        clicked
    }

    fn draw_format_row_tail(
        &self,
        pos: (usize, usize),
        name: &str,
        view: &BrowserView,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let min = self.ui.item_rect_min();
        let shown = (self.drawing, self.state.document);
        drawing_tree::use_sheet_format(self.ui, shown, pos, actions);
        let glyph = drawing_tree::drawing_row_glyph(name);
        browser_art::prefix(self.ui, view, glyph, [min[0] + 2., min[1]]);
    }
}

fn draw_branch_guide(ui: &Ui, guide_x: f32, guide_top: f32) {
    let guide_bottom = ui.cursor_screen_pos()[1];
    if guide_bottom > guide_top {
        let color = crate::theme::border_subtle(ui);
        ui.get_window_draw_list()
            .add_line([guide_x, guide_top], [guide_x, guide_bottom], color)
            .build();
    }
}

/// Render a drawing browser branch (`Drawing Resources` or a sheet entry) with icon,
/// active/inactive styling, double-click activation, and sheet context menu.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sheet_branch_node<'a>(
    ui: &'a Ui,
    state: &GuiCommandState,
    drawing: Option<&DrawingDocument>,
    branch: usize,
    label: &str,
    expansion: Option<bool>,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) -> Option<TreeNodeToken<'a>> {
    if branch == 0 {
        return resources_branch_node(ui, label, expansion, view);
    }
    let sheet_index = branch - 1;
    let is_active = drawing.is_some_and(|doc| doc.active_sheet() == sheet_index);
    let token = draw_sheet_node(ui, (branch, label, is_active), expansion, view);
    handle_sheet_clicks(ui, state, sheet_index, view, actions);
    open_sheet_popup(ui, (state, drawing), sheet_index, view, actions);
    token
}

fn resources_branch_node<'a>(
    ui: &'a Ui,
    label: &str,
    expansion: Option<bool>,
    view: &BrowserView,
) -> Option<TreeNodeToken<'a>> {
    let node = ui
        .tree_node_config(format!("    {label}###draw-branch-0"))
        .default_open(true);
    let token = push_branch(node, expansion);
    crate::accessibility::record_tree_item(ui, label, true);
    let glyph = crate::icons::IconGlyph::NewDrawing;
    browser_art::prefix(ui, view, glyph, browser_art::tree_label_anchor(ui));
    token
}

fn draw_sheet_node<'a>(
    ui: &'a Ui,
    (branch, label, active): (usize, &str, bool),
    expansion: Option<bool>,
    view: &BrowserView,
) -> Option<TreeNodeToken<'a>> {
    let sel = view.selected_drawing_sheet == Some(branch - 1);
    let muted = (!active).then(|| push_disabled_text(ui));
    let id = format!("    {label}###draw-branch-{branch}");
    let token = push_sheet_tree(ui, id, sel, expansion);
    crate::accessibility::record_tree_item(ui, label, true);
    drop(muted);
    let glyph = crate::icons::IconGlyph::DrawingSheet;
    browser_art::prefix(ui, view, glyph, browser_art::tree_label_anchor(ui));
    token
}

fn push_disabled_text(ui: &Ui) -> imgui::ColorStackToken<'_> {
    ui.push_style_color(StyleColor::Text, ui.style_color(StyleColor::TextDisabled))
}

fn push_sheet_tree<'a>(
    ui: &'a Ui,
    id: String,
    selected: bool,
    expansion: Option<bool>,
) -> Option<TreeNodeToken<'a>> {
    let node = ui
        .tree_node_config(id)
        .open_on_arrow(true)
        .default_open(true)
        .selected(selected);
    push_branch(node, expansion)
}

fn push_branch<'a>(
    node: imgui::TreeNode<'a, String>,
    expansion: Option<bool>,
) -> Option<TreeNodeToken<'a>> {
    match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    }
}

fn handle_sheet_clicks(
    ui: &Ui,
    state: &GuiCommandState,
    sheet_index: usize,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.is_item_clicked() && !ui.is_item_toggled_open() {
        view.selected_drawing_sheet = Some(sheet_index);
        view.selected_row = None;
        view.selected_drawing_view = None;
    }
    if sheet_double_clicked(ui)
        && let Some(drawing) = state.document
    {
        push_sheet(
            actions,
            GuiDrawingSheetAction::Activate {
                drawing,
                sheet_index,
            },
        );
    }
}

fn sheet_double_clicked(ui: &Ui) -> bool {
    ui.is_item_hovered()
        && ui.is_mouse_double_clicked(MouseButton::Left)
        && !ui.is_item_toggled_open()
}

fn push_sheet(actions: &mut Vec<GuiShellAction>, act: GuiDrawingSheetAction) {
    actions.push(GuiShellAction::DrawingSheet(act));
}

fn open_sheet_popup(
    ui: &Ui,
    (state, drawing): (&GuiCommandState, Option<&DrawingDocument>),
    sheet_index: usize,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let popup_id = format!("##sheet-ctx-{sheet_index}");
    if ui.is_item_hovered() && ui.is_mouse_released(MouseButton::Right) {
        view.selected_drawing_sheet = Some(sheet_index);
        ui.open_popup(&popup_id);
    }
    if let Some(_p) = ui.popup_menu(&popup_id)
        && let (Some(drawing), Some(doc)) = (state.document, drawing)
    {
        SheetMenuCtx::new(ui, drawing, doc, sheet_index).draw(view, actions);
    }
}

struct SheetMenuCtx<'a> {
    ui: &'a Ui,
    drawing: u64,
    doc: &'a DrawingDocument,
    sheet_index: usize,
}

impl<'a> SheetMenuCtx<'a> {
    fn new(ui: &'a Ui, drawing: u64, doc: &'a DrawingDocument, sheet_index: usize) -> Self {
        Self {
            ui,
            drawing,
            doc,
            sheet_index,
        }
    }

    fn draw(&self, view: &mut BrowserView, actions: &mut Vec<GuiShellAction>) {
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
        let has_sheet = self.doc.sheets().get(sheet_index).is_some();
        if crate::accessibility::menu_item(self.ui, "Copy") && has_sheet {
            view.copied_drawing_sheet = true;
            push_sheet(
                actions,
                GuiDrawingSheetAction::CopySheet {
                    drawing,
                    sheet_index,
                },
            );
        }
        let can_del = self.doc.sheets().len() > 1;
        self.item(
            "Delete",
            can_del,
            GuiDrawingSheetAction::DeleteSheet {
                drawing,
                sheet_index,
            },
            actions,
        );
    }

    fn nav_items(&self, actions: &mut Vec<GuiShellAction>) {
        let (drawing, sheet_index) = (self.drawing, self.sheet_index);
        let (count, active) = (self.doc.sheets().len(), self.doc.active_sheet());
        if crate::accessibility::menu_item_shortcut(
            self.ui,
            "Previous Sheet",
            "Ctrl+Page Up",
            active > 0,
        ) {
            push_sheet(actions, GuiDrawingSheetAction::PreviousSheet { drawing });
        }
        let next = active + 1 < count;
        if crate::accessibility::menu_item_shortcut(self.ui, "Next Sheet", "Ctrl+Page Down", next) {
            push_sheet(actions, GuiDrawingSheetAction::NextSheet { drawing });
        }
        self.item(
            "Activate",
            sheet_index != active,
            GuiDrawingSheetAction::Activate {
                drawing,
                sheet_index,
            },
            actions,
        );
    }

    fn view_items(&self, actions: &mut Vec<GuiShellAction>) {
        let (drawing, sheet_index) = (self.drawing, self.sheet_index);
        if crate::accessibility::menu_item(self.ui, "Base View") {
            actions.push(GuiShellAction::Command("Drawing.BaseView"));
        }
        self.item(
            "Create Sheet Format",
            true,
            GuiDrawingSheetAction::CreateFormat {
                drawing,
                sheet_index,
            },
            actions,
        );
        self.item(
            "Edit Sheet",
            true,
            GuiDrawingSheetAction::EditSheet {
                drawing,
                sheet_index,
            },
            actions,
        );
    }
}

fn sheet_expand_items(ui: &Ui, view: &mut BrowserView) {
    if crate::accessibility::menu_item(ui, "Expand All Children") {
        view.set_expansion(true);
    }
    if crate::accessibility::menu_item(ui, "Collapse All Children") {
        view.set_expansion(false);
    }
}

/// Render the drawing document browser root row with a right-click context menu for Paste and New Sheet.
pub(crate) fn drawing_root_row(
    ui: &Ui,
    state: &GuiCommandState,
    name: &str,
    glyph: crate::icons::IconGlyph,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let pos = ui.cursor_screen_pos();
    let _ = crate::widget_abi::selectable(ui, "##drawing-browser-root-row", false, false);
    crate::accessibility::record_tree_item(ui, name, true);
    browser_art::prefix(ui, view, glyph, pos);
    let color = ui.style_color(StyleColor::Text);
    crate::widget_abi::literal_text(ui, [pos[0] + 20., pos[1]], color, name);
    open_drawing_root_popup(ui, state, view, actions);
}

fn open_drawing_root_popup(
    ui: &Ui,
    state: &GuiCommandState,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.is_item_hovered() && ui.is_mouse_released(MouseButton::Right) {
        ui.open_popup(DRAWING_ROOT_MENU);
    }
    if let Some(_popup) = ui.popup_menu(DRAWING_ROOT_MENU)
        && let Some(drawing) = state.document
    {
        drawing_root_menu_items(ui, drawing, view, actions);
    }
}

fn drawing_root_menu_items(
    ui: &Ui,
    drawing: u64,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let copied = view.copied_drawing_sheet;
    if crate::accessibility::menu_item_enabled(ui, "Paste", copied) && copied {
        push_sheet(actions, GuiDrawingSheetAction::PasteSheet { drawing });
    }
    if crate::accessibility::menu_item(ui, "New Sheet") {
        let act = GuiDrawingSheetAction::NewSheet {
            drawing,
            format: None,
        };
        push_sheet(actions, act);
    }
    ui.separator();
    sheet_expand_items(ui, view);
}
