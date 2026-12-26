// SPDX-License-Identifier: GPL-2.0-only
//! Drawing browser sheet-branch rendering, context menus, double-click activation, and root paste menu.
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::BrowserView;
use crate::declarative::view_models::drawing::GuiDrawingDocument as DrawingDocument;
use crate::{GuiCommandState, GuiDrawingSheetAction, GuiShellAction};
use imgui::{MouseButton, StyleColor, TreeNodeToken, Ui};

const DRAWING_ROOT_MENU: &str = "##drawing-root-menu";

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
        let node = ui
            .tree_node_config(format!("    {label}###draw-branch-0"))
            .default_open(true);
        let token = match expansion {
            Some(open) => node.opened(open, imgui::Condition::Always).push(),
            None => node.push(),
        };
        crate::accessibility::record_tree_item(ui, label, true);
        crate::browser::browser_art::prefix(
            ui,
            view,
            crate::icons::IconGlyph::NewDrawing,
            crate::browser::browser_art::tree_label_anchor(ui),
        );
        return token;
    }

    let sheet_index = branch - 1;
    let is_active = drawing.is_some_and(|doc| doc.active_sheet() == sheet_index);
    let is_selected = view.selected_drawing_sheet == Some(sheet_index);
    let inactive_color = (!is_active).then(|| {
        let muted = ui.style_color(StyleColor::TextDisabled);
        ui.push_style_color(StyleColor::Text, muted)
    });
    let node = ui
        .tree_node_config(format!("    {label}###draw-branch-{branch}"))
        .open_on_arrow(true)
        .default_open(true)
        .selected(is_selected);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    crate::accessibility::record_tree_item(ui, label, true);
    drop(inactive_color);
    crate::browser::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::DrawingSheet,
        crate::browser::browser_art::tree_label_anchor(ui),
    );

    if ui.is_item_clicked() && !ui.is_item_toggled_open() {
        view.selected_drawing_sheet = Some(sheet_index);
        view.selected_row = None;
        view.selected_drawing_view = None;
    }
    if ui.is_item_hovered()
        && ui.is_mouse_double_clicked(MouseButton::Left)
        && !ui.is_item_toggled_open()
        && let Some(doc_id) = state.document
    {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::Activate {
                drawing: doc_id,
                sheet_index,
            },
        ));
    }

    let popup_id = format!("##sheet-ctx-{sheet_index}");
    if ui.is_item_hovered() && ui.is_mouse_released(MouseButton::Right) {
        view.selected_drawing_sheet = Some(sheet_index);
        ui.open_popup(&popup_id);
    }
    if let Some(_popup) = ui.popup_menu(&popup_id)
        && let (Some(doc_id), Some(doc)) = (state.document, drawing)
    {
        sheet_context_menu(ui, doc_id, doc, sheet_index, view, actions);
    }

    token
}

fn sheet_context_menu(
    ui: &Ui,
    doc_id: u64,
    doc: &DrawingDocument,
    sheet_index: usize,
    view: &mut BrowserView,
    actions: &mut Vec<GuiShellAction>,
) {
    let sheet_count = doc.sheets().len();
    let active = doc.active_sheet();

    if crate::accessibility::menu_item(ui, "Copy") && doc.sheets().get(sheet_index).is_some() {
        view.copied_drawing_sheet = true;
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::CopySheet {
                drawing: doc_id,
                sheet_index,
            },
        ));
    }
    if crate::accessibility::menu_item_enabled(ui, "Delete", sheet_count > 1) {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::DeleteSheet {
                drawing: doc_id,
                sheet_index,
            },
        ));
    }
    ui.separator();
    if crate::accessibility::menu_item_shortcut(ui, "Previous Sheet", "Ctrl+Page Up", active > 0) {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::PreviousSheet { drawing: doc_id },
        ));
    }
    if crate::accessibility::menu_item_shortcut(
        ui,
        "Next Sheet",
        "Ctrl+Page Down",
        active + 1 < sheet_count,
    ) {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::NextSheet { drawing: doc_id },
        ));
    }
    if crate::accessibility::menu_item_enabled(ui, "Activate", sheet_index != active) {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::Activate {
                drawing: doc_id,
                sheet_index,
            },
        ));
    }
    ui.separator();
    if crate::accessibility::menu_item(ui, "Base View") {
        actions.push(GuiShellAction::Command("Drawing.BaseView"));
    }
    if crate::accessibility::menu_item(ui, "Create Sheet Format") {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::CreateFormat {
                drawing: doc_id,
                sheet_index,
            },
        ));
    }
    if crate::accessibility::menu_item(ui, "Edit Sheet") {
        actions.push(GuiShellAction::DrawingSheet(
            GuiDrawingSheetAction::EditSheet {
                drawing: doc_id,
                sheet_index,
            },
        ));
    }
    ui.separator();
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
    let position = ui.cursor_screen_pos();
    let _chosen = crate::widget_abi::selectable(ui, "##drawing-browser-root-row", false, false);
    crate::accessibility::record_tree_item(ui, name, true);
    crate::browser::browser_art::prefix(ui, view, glyph, position);
    crate::widget_abi::literal_text(
        ui,
        [position[0] + 20., position[1]],
        ui.style_color(StyleColor::Text),
        name,
    );
    if ui.is_item_hovered() && ui.is_mouse_released(MouseButton::Right) {
        ui.open_popup(DRAWING_ROOT_MENU);
    }
    if let Some(_popup) = ui.popup_menu(DRAWING_ROOT_MENU)
        && let Some(doc_id) = state.document
    {
        let has_copied = view.copied_drawing_sheet;
        if crate::accessibility::menu_item_enabled(ui, "Paste", has_copied) && has_copied {
            actions.push(GuiShellAction::DrawingSheet(
                GuiDrawingSheetAction::PasteSheet { drawing: doc_id },
            ));
        }
        if crate::accessibility::menu_item(ui, "New Sheet") {
            actions.push(GuiShellAction::DrawingSheet(
                GuiDrawingSheetAction::NewSheet {
                    drawing: doc_id,
                    format: None,
                },
            ));
        }
        ui.separator();
        if crate::accessibility::menu_item(ui, "Expand All Children") {
            view.set_expansion(true);
        }
        if crate::accessibility::menu_item(ui, "Collapse All Children") {
            view.set_expansion(false);
        }
    }
}
