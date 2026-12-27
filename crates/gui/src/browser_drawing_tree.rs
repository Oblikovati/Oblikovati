// SPDX-License-Identifier: GPL-2.0-only
//! Drawing browser branches derived from the authored sheets and views.
use crate::accessible_controls::AccessibleControls;
use crate::declarative::view_models::drawing::{
    GuiDrawingAnnotationDefinition as Annotation, GuiDrawingBaseViewDefinition as DrawingViewRow,
    GuiDrawingDocument as DrawingDocument, GuiDrawingSheetRecipe as DrawingSheetRecipe,
};

pub(crate) type DrawingBranch = (String, Vec<String>);

pub(crate) fn drawing_tree(drawing: Option<&DrawingDocument>) -> Vec<DrawingBranch> {
    let mut branches = vec![("Drawing Resources".into(), resource_rows(drawing))];
    if let Some(drawing) = drawing {
        branches.extend(
            drawing
                .sheets()
                .iter()
                .enumerate()
                .map(|(idx, sheet)| (drawing.sheet_browser_label(idx), sheet_rows(sheet))),
        );
    }
    branches
}

/// The sheet formats of the drawing are below the row "Sheet Formats".
fn resource_rows(drawing: Option<&DrawingDocument>) -> Vec<String> {
    let formats = drawing.map_or(&[][..], |drawing| &drawing.sheet_formats);
    let first = std::iter::once("Sheet Formats".to_owned());
    let last = ["Default Border", "Default Title Block"].map(String::from);
    first.chain(formats.iter().cloned()).chain(last).collect()
}

/// The sheet format that a row of the branch "Drawing Resources" shows.
fn format_at(drawing: Option<&DrawingDocument>, branch: usize, row: usize) -> Option<&String> {
    let formats = &drawing?.sheet_formats;
    (branch == 0).then(|| formats.get(row.checked_sub(1)?))?
}

/// A double-click on a sheet format, or New Sheet from its menu, makes a sheet with that format.
pub(crate) fn use_sheet_format(
    ui: &imgui::Ui,
    (drawing, drawing_id): (Option<&DrawingDocument>, Option<u64>),
    (branch, row): (usize, usize),
    actions: &mut Vec<crate::GuiShellAction>,
) {
    let Some((format, drawing)) = format_at(drawing, branch, row).zip(drawing_id) else {
        return;
    };
    if sheet_format_chosen(ui, row) {
        let action = crate::GuiDrawingSheetAction::NewSheet {
            drawing,
            format: Some(format.clone()),
        };
        actions.push(crate::GuiShellAction::DrawingSheet(action));
    }
}

fn sheet_format_chosen(ui: &imgui::Ui, row: usize) -> bool {
    let is_hovered = ui.is_item_hovered();
    let mut is_chosen = is_hovered && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
    let menu = format!("sheet-format-menu-{row}");
    if is_hovered && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(&menu);
    }
    if let Some(_menu) = ui.popup_menu(&menu) {
        is_chosen |= crate::accessibility::menu_item(ui, "New Sheet");
    }
    is_chosen
}

fn sheet_rows(sheet: &DrawingSheetRecipe) -> Vec<String> {
    let mut rows = Vec::new();
    if sheet.border {
        rows.push("Default Border".into());
    }
    if !sheet.title_block.is_empty() {
        rows.push("Title Block".into());
    }
    let views = sheet.views.iter();
    let views = views.filter(|view| view.parent_view.is_none());
    rows.extend(views.map(|view| view.name.clone()));
    rows.extend(sheet.annotations.iter().map(|annotation| match annotation {
        Annotation::GeneralTable(table) => table.browser_label(),
        _ => annotation.display_label(),
    }));
    rows
}

/// The sheet and the view that a row of the branch shows; the other rows are not views.
pub(crate) fn view_at_row<'a>(
    drawing: Option<&'a DrawingDocument>,
    branch: usize,
    row_name: &str,
) -> Option<(&'a DrawingSheetRecipe, &'a DrawingViewRow)> {
    let sheet = drawing?.sheets().get(branch.checked_sub(1)?)?;
    let view = sheet.views.iter().find(|view| view.name == row_name)?;
    Some((sheet, view))
}

/// The name of the table that a row of the branch shows; the other rows are not tables.
pub(crate) fn table_at_row<'a>(
    drawing: Option<&'a DrawingDocument>,
    branch: usize,
    label: &str,
) -> Option<&'a str> {
    let sheet = drawing?.sheets().get(branch.checked_sub(1)?)?;
    sheet.annotations.iter().find_map(|item| match item {
        Annotation::GeneralTable(table) if table.browser_label() == label => Some(&*table.name),
        _ => None,
    })
}

pub(crate) const SHEET_TITLE_BLOCK: &str = "Title Block";
/// What a title block holds, one level under its row on the sheet.
pub(crate) const TITLE_BLOCK_FIELD: &str = "Field Text";
pub(crate) fn drawing_row_glyph(name: &str) -> crate::icons::IconGlyph {
    use crate::icons::IconGlyph;
    if name.contains("Border") || name.contains("Sheet") {
        IconGlyph::DrawingSheet
    } else if name.contains("Title") || name.contains("Note") || name.contains("Text") {
        IconGlyph::Annotation
    } else if name.contains("Weld") {
        IconGlyph::DrawingWeld
    } else if name.contains("Surface") {
        IconGlyph::DrawingSurface
    } else if name.contains("TABLE") || name.contains("Table") {
        IconGlyph::DrawingGeneralTable
    } else {
        IconGlyph::DrawingBase
    }
}

/// A selectable row that is also a branch: its arrow opens it, its text selects it.
pub(crate) fn title_block_row(
    ui: &imgui::Ui,
    expansion: Option<bool>,
    selected: bool,
    view: &crate::application::workspace_layout::browser_view::BrowserView,
) -> bool {
    let token = push_title_block_node(ui, expansion, selected);
    decorate_title_block_row(ui, selected, view);
    let chosen = ui.is_item_clicked() && !ui.is_item_toggled_open();
    if token.is_some() {
        ui.plain_text(TITLE_BLOCK_FIELD);
        crate::accessibility::record_tree_item(ui, TITLE_BLOCK_FIELD, true);
    }
    chosen
}

fn decorate_title_block_row(
    ui: &imgui::Ui,
    selected: bool,
    view: &crate::application::workspace_layout::browser_view::BrowserView,
) {
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(
        ui,
        role,
        SHEET_TITLE_BLOCK,
        true,
        Some(selected),
    );
    let anchor = super::browser_art::tree_label_anchor(ui);
    super::browser_art::prefix(ui, view, crate::icons::IconGlyph::Annotation, anchor);
}

fn push_title_block_node<'a>(
    ui: &'a imgui::Ui,
    expansion: Option<bool>,
    selected: bool,
) -> Option<imgui::TreeNodeToken<'a>> {
    let node = ui
        .tree_node_config(format!("    {SHEET_TITLE_BLOCK}###sheet-title-block"))
        .open_on_arrow(true)
        .default_open(true)
        .selected(selected);
    match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarative::view_models::drawing::GuiDrawingBaseViewDefinition as DrawingBaseViewDefinition;
    #[test]
    fn tree_follows_the_authored_sheets_and_views() {
        let mut drawing = DrawingDocument::new();
        drawing.set_model_reference("source.opd").unwrap();
        let mut second = DrawingSheetRecipe::a3_landscape("Detail");
        second.border = false;
        drawing.add_sheet(second).unwrap();
        drawing
            .add_base_view_definition(
                1,
                DrawingBaseViewDefinition::new("Front", 1., [20., 30.]).unwrap(),
            )
            .unwrap();
        let branches = drawing_tree(Some(&drawing));
        assert_eq!(branches[1].0, "Sheet:1");
        assert_eq!(
            branches[2],
            ("Detail".into(), vec!["Title Block".into(), "Front".into()])
        );
        assert_eq!(drawing_tree(None).len(), 1);
    }
}
