// SPDX-License-Identifier: GPL-2.0-only
//! Drawing browser branches derived from the authored sheets and views.
use oblikovati_model::drawing::{DrawingDocument, DrawingSheetRecipe};

pub(crate) type DrawingBranch = (String, Vec<String>);

pub(crate) fn drawing_tree(drawing: Option<&DrawingDocument>) -> Vec<DrawingBranch> {
    let resources = ["Sheet Formats", "Default Border", "Default Title Block"];
    let mut branches = vec![(
        "Drawing Resources".into(),
        resources.map(String::from).into(),
    )];
    if let Some(drawing) = drawing {
        branches.extend(
            drawing
                .sheets()
                .iter()
                .map(|sheet| sheet_branch(sheet, drawing.model_reference())),
        );
    }
    branches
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
    rows.extend(
        sheet
            .annotations
            .iter()
            .map(|annotation| annotation.name().to_owned()),
    );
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
                .section
                .as_ref()
                .map(|s| s.sketch_name.clone())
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
    } else {
        IconGlyph::DrawingBase
    }
}

/// Render a parent base view row with its nested projected/detail/section children underneath.
pub(crate) fn nested_view_row(
    ui: &imgui::Ui,
    expansion: Option<bool>,
    selected: bool,
    (branch, row): (usize, usize),
    name: &str,
    children: &[(String, String, u8)],
    view: &mut crate::application::workspace_layout::browser_view::BrowserView,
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
    super::browser_art::prefix(
        ui,
        view,
        drawing_row_glyph(name),
        super::browser_art::tree_label_anchor(ui),
    );
    let clicked = ui.is_item_clicked() && !ui.is_item_toggled_open();
    if token.is_some() {
        for (child_idx, (internal_name, display_label, kind)) in children.iter().enumerate() {
            let is_sketch = *kind == 3;
            let child_selected =
                !is_sketch && view.selected_drawing_view.as_deref() == Some(internal_name.as_str());
            if ui
                .selectable_config(format!(
                    "     {display_label}###draw-child-{branch}-{row}-{child_idx}"
                ))
                .selected(child_selected)
                .build()
                && !is_sketch
            {
                view.selected_row = None;
                view.selected_drawing_view = Some(internal_name.clone());
            }
            if !is_sketch
                && ui.is_item_hovered()
                && ui.is_mouse_double_clicked(imgui::MouseButton::Left)
            {
                view.edit_drawing_view = Some(internal_name.clone());
            }
            let min = ui.item_rect_min();
            let glyph = match *kind {
                1 => crate::icons::IconGlyph::DrawingDetail,
                2 => crate::icons::IconGlyph::DrawingSection,
                3 => crate::icons::IconGlyph::CreateSketch,
                _ => crate::icons::IconGlyph::DrawingProjected,
            };
            super::browser_art::prefix(ui, view, glyph, [min[0] + 2., min[1]]);
        }
    }
    clicked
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
    super::browser_art::prefix(
        ui,
        view,
        crate::icons::IconGlyph::Annotation,
        super::browser_art::tree_label_anchor(ui),
    );
    let chosen = ui.is_item_clicked() && !ui.is_item_toggled_open();
    if token.is_some() {
        ui.text(TITLE_BLOCK_FIELD);
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::drawing::DrawingBaseViewDefinition;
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
                DrawingBaseViewDefinition::new(
                    "Front",
                    oblikovati_api::types::BASE_VIEW_FRONT,
                    1.,
                    [20., 30.],
                )
                .unwrap(),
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
