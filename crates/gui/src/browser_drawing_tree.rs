// SPDX-License-Identifier: GPL-2.0-only
//! Drawing browser branches derived from the authored sheets and views.
use crate::accessible_controls::AccessibleControls;
use crate::declarative::view_models::drawing::{
    GuiDrawingDocument as DrawingDocument, GuiDrawingSheetRecipe as DrawingSheetRecipe,
};

pub(crate) type DrawingBranch = (String, Vec<String>);

pub(crate) fn drawing_tree(drawing: Option<&DrawingDocument>) -> Vec<DrawingBranch> {
    let mut branches = vec![("Drawing Resources".into(), resource_rows(drawing))];
    if let Some(drawing) = drawing {
        branches.extend(drawing.sheets().iter().enumerate().map(|(idx, sheet)| {
            let mut branch = sheet_branch(sheet, drawing.model_reference());
            branch.0 = drawing.sheet_browser_label(idx);
            branch
        }));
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
    let is_hovered = ui.is_item_hovered();
    let mut is_chosen = is_hovered && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
    let menu = format!("sheet-format-menu-{row}");
    if is_hovered && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(&menu);
    }
    if let Some(_menu) = ui.begin_popup(&menu) {
        is_chosen |= crate::accessibility::menu_item(ui, "New Sheet");
    }
    if is_chosen {
        let format = Some(format.clone());
        let action = crate::GuiDrawingSheetAction::NewSheet { drawing, format };
        actions.push(crate::GuiShellAction::DrawingSheet(action));
    }
}

fn sheet_branch(sheet: &DrawingSheetRecipe, reference: &str) -> DrawingBranch {
    let mut rows = Vec::new();
    if sheet.border {
        rows.push("Default Border".into());
    }
    if !sheet.title_block.is_empty() {
        rows.push("Title Block".into());
    }
    let model = std::path::Path::new(reference)
        .file_name()
        .and_then(std::ffi::OsStr::to_str);
    rows.extend(
        sheet
            .views
            .iter()
            .filter(|view| view.parent_view.is_none())
            .map(|view| match model {
                Some(model) if !sheet.annotations.is_empty() => format!("{} ({model})", view.name),
                _ => view.name.clone(),
            }),
    );
    rows.extend(sheet.annotations.iter().map(|annotation| match annotation {
        crate::declarative::view_models::drawing::GuiDrawingAnnotationDefinition::GeneralTable(
            table,
        ) => table.browser_label(),
        _ => annotation.display_label(),
    }));
    (sheet.name.clone(), rows)
}

/// Return child entries `(internal_name, display_label, kind)` nested under a parent view.
pub(crate) fn projected_children(
    drawing: Option<&DrawingDocument>,
    branch: usize,
    row_label: &str,
) -> Vec<(String, String, u8)> {
    if branch == 0 {
        return Vec::new();
    }
    let Some(sheet) = drawing.and_then(|doc| doc.sheets().get(branch - 1)) else {
        return Vec::new();
    };
    let parent_name = row_label.split(" (").next().unwrap_or(row_label);
    let mut entries = Vec::new();
    for view in sheet
        .views
        .iter()
        .filter(|view| view.parent_view.as_deref() == Some(parent_name))
    {
        if view.kind == oblikovati_api::types::DRAWING_VIEW_SECTION {
            let sketch_label = view
                .section_sketch_label
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("Sketch {}", view.display_identifier()));
            entries.push((format!("{}#sketch", view.name), sketch_label, 3));
            let id = view.display_identifier();
            entries.push((view.name.clone(), format!("SECTION {id}-{id}"), 2));
        } else {
            let kind = if view.kind == oblikovati_api::types::DRAWING_VIEW_DETAIL {
                1
            } else {
                0
            };
            entries.push((
                view.name.clone(),
                view.display_identifier().to_owned(),
                kind,
            ));
        }
    }
    entries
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

/// Return break entry names attached to a view on the given sheet branch.
pub(crate) fn view_breaks(
    drawing: Option<&DrawingDocument>,
    branch: usize,
    view_name: &str,
) -> Vec<String> {
    if branch == 0 {
        return Vec::new();
    }
    let Some(sheet) = drawing.and_then(|doc| doc.sheets().get(branch - 1)) else {
        return Vec::new();
    };
    let raw = view_name.split(" (").next().unwrap_or(view_name);
    sheet
        .views
        .iter()
        .find(|view| view.name == raw)
        .map(|view| view.breaks.iter().map(|b| b.name.clone()).collect())
        .unwrap_or_default()
}

/// Render a parent base view row with its nested breaks and projected/detail/section children.
#[allow(clippy::too_many_arguments)]
pub(crate) fn nested_view_row(
    ui: &imgui::Ui,
    drawing: Option<&DrawingDocument>,
    drawing_id: Option<u64>,
    expansion: Option<bool>,
    selected: bool,
    (branch, row): (usize, usize),
    name: &str,
    children: &[(String, String, u8)],
    view: &mut crate::application::workspace_layout::browser_view::BrowserView,
    actions: &mut Vec<crate::GuiShellAction>,
) -> bool {
    let node = ui
        .tree_node_config(format!("    {name}###draw-row-{branch}-{row}"))
        .open_on_arrow(true)
        .default_open(true)
        .selected(selected);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    let label = name.split(" (").next().unwrap_or(name);
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, label, true, Some(selected));
    super::browser_art::prefix(
        ui,
        view,
        drawing_row_glyph(name),
        super::browser_art::tree_label_anchor(ui),
    );
    let clicked = ui.is_item_clicked() && !ui.is_item_toggled_open();
    if ui.is_item_hovered() && ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
        edit_view(drawing_id, name.split(" (").next().unwrap_or(name), actions);
    }
    if token.is_some() {
        let parent_raw = name.split(" (").next().unwrap_or(name);
        for (b_idx, break_name) in view_breaks(drawing, branch, parent_raw).iter().enumerate() {
            draw_break_entry(
                ui,
                drawing_id,
                parent_raw,
                break_name,
                &format!("draw-brk-p-{branch}-{row}-{b_idx}"),
                view,
                actions,
            );
        }
        for (child_idx, (internal_name, display_label, kind)) in children.iter().enumerate() {
            let is_sketch = *kind == 3;
            let child_selected =
                !is_sketch && view.selected_drawing_view.as_deref() == Some(internal_name.as_str());
            let child_breaks = if is_sketch {
                Vec::new()
            } else {
                view_breaks(drawing, branch, internal_name)
            };
            let glyph = match *kind {
                1 => crate::icons::IconGlyph::DrawingDetail,
                2 => crate::icons::IconGlyph::DrawingSection,
                3 => crate::icons::IconGlyph::CreateSketch,
                _ => crate::icons::IconGlyph::DrawingProjected,
            };
            if child_breaks.is_empty() {
                if ui
                    .choice_row_config(format!(
                        "     {display_label}###draw-child-{branch}-{row}-{child_idx}"
                    ))
                    .selected(child_selected)
                    .build()
                    && !is_sketch
                {
                    view.selected_row = None;
                    view.selected_drawing_sketch = None;
                    view.selected_drawing_view = Some(internal_name.clone());
                }
                crate::accessibility::record_tree_item(ui, display_label, true);
                if !is_sketch
                    && ui.is_item_hovered()
                    && ui.is_mouse_double_clicked(imgui::MouseButton::Left)
                {
                    edit_view(drawing_id, internal_name, actions);
                }
                let min = ui.item_rect_min();
                super::browser_art::prefix(ui, view, glyph, [min[0] + 2., min[1]]);
            } else {
                let cnode = ui
                    .tree_node_config(format!(
                        "    {display_label}###draw-child-{branch}-{row}-{child_idx}"
                    ))
                    .open_on_arrow(true)
                    .default_open(true)
                    .selected(child_selected);
                let ctoken = match expansion {
                    Some(open) => cnode.opened(open, imgui::Condition::Always).push(),
                    None => cnode.push(),
                };
                crate::accessibility::record_tree_item(ui, display_label, true);
                super::browser_art::prefix(
                    ui,
                    view,
                    glyph,
                    super::browser_art::tree_label_anchor(ui),
                );
                if ui.is_item_clicked() && !ui.is_item_toggled_open() {
                    view.selected_row = None;
                    view.selected_drawing_sketch = None;
                    view.selected_drawing_view = Some(internal_name.clone());
                }
                if ui.is_item_hovered() && ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
                    edit_view(drawing_id, internal_name, actions);
                }
                if ctoken.is_some() {
                    for (b_idx, break_name) in child_breaks.iter().enumerate() {
                        draw_break_entry(
                            ui,
                            drawing_id,
                            internal_name,
                            break_name,
                            &format!("draw-brk-c-{branch}-{row}-{child_idx}-{b_idx}"),
                            view,
                            actions,
                        );
                    }
                }
            }
        }
    }
    clicked
}

/// Open the panel of a view after a double-click on its row.
fn edit_view(drawing: Option<u64>, view: &str, actions: &mut Vec<crate::GuiShellAction>) {
    let edit = |drawing| crate::GuiDrawingSheetAction::EditView {
        drawing,
        view: view.to_owned(),
    };
    actions.extend(drawing.map(edit).map(crate::GuiShellAction::DrawingSheet));
}

/// A view without children has a flat row; the other rows of a sheet are not views.
pub(crate) fn edit_flat_view(
    ui: &imgui::Ui,
    (drawing, drawing_id): (Option<&DrawingDocument>, Option<u64>),
    branch: usize,
    name: &str,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    if !ui.is_item_hovered() || !ui.is_mouse_double_clicked(imgui::MouseButton::Left) {
        return;
    }
    let sheet = branch.checked_sub(1).zip(drawing);
    let sheet = sheet.and_then(|(index, doc)| doc.sheets().get(index));
    if sheet.is_some_and(|sheet| sheet.views.iter().any(|view| view.name == name)) {
        edit_view(drawing_id, name, actions);
    }
}

fn draw_break_entry(
    ui: &imgui::Ui,
    drawing_id: Option<u64>,
    view_name: &str,
    break_name: &str,
    id_suffix: &str,
    view: &mut crate::application::workspace_layout::browser_view::BrowserView,
    actions: &mut Vec<crate::GuiShellAction>,
) {
    let selected = view
        .highlighted_drawing_break
        .as_ref()
        .is_some_and(|(v, b)| v == view_name && b == break_name);
    if ui
        .choice_row_config(format!("     {break_name}###{id_suffix}"))
        .selected(selected)
        .build()
    {
        view.highlighted_drawing_break = Some((view_name.to_owned(), break_name.to_owned()));
    }
    crate::accessibility::record_tree_item(ui, break_name, true);
    let min = ui.item_rect_min();
    super::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::DrawingBreak,
        [min[0] + 2., min[1]],
    );
    let popup_id = format!("##break-ctx-{id_suffix}");
    if ui.is_item_hovered() && ui.is_mouse_released(imgui::MouseButton::Right) {
        view.highlighted_drawing_break = Some((view_name.to_owned(), break_name.to_owned()));
        ui.open_popup(&popup_id);
    }
    if let Some(_popup) = ui.begin_popup(&popup_id) {
        view.highlighted_drawing_break = Some((view_name.to_owned(), break_name.to_owned()));
        if crate::accessibility::menu_item(ui, "Edit Break") {
            actions.extend(drawing_id.map(|drawing| {
                let view = view_name.to_owned();
                crate::GuiShellAction::DrawingSheet(crate::GuiDrawingSheetAction::EditBreak {
                    drawing,
                    view,
                })
            }));
        }
        if crate::accessibility::menu_item(ui, "Delete") && drawing_id.is_some() {
            actions.push(crate::GuiShellAction::Command("Drawing.DeleteBreak"));
            view.highlighted_drawing_break = None;
        }
    }
}

/// A selectable row that is also a branch: its arrow opens it, its text selects it.
pub(crate) fn title_block_row(
    ui: &imgui::Ui,
    expansion: Option<bool>,
    selected: bool,
    view: &crate::application::workspace_layout::browser_view::BrowserView,
) -> bool {
    let node = ui
        .tree_node_config(format!("    {SHEET_TITLE_BLOCK}###sheet-title-block"))
        .open_on_arrow(true)
        .default_open(true)
        .selected(selected);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    crate::accessibility::record_tree_item(ui, SHEET_TITLE_BLOCK, true);
    super::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::Annotation,
        super::browser_art::tree_label_anchor(ui),
    );
    let chosen = ui.is_item_clicked() && !ui.is_item_toggled_open();
    if token.is_some() {
        ui.plain_text(TITLE_BLOCK_FIELD);
    }
    chosen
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
