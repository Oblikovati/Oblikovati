// SPDX-License-Identifier: GPL-2.0-only
//! The controls that hold other controls (#4411).

use super::{
    grid_layout::{PlacedCell, place_cells, track_widths},
    pen::PanelPen,
};
use crate::{GuiAccessibleRole as Role, accessible_controls::AccessibleControls};
use imgui::CollapsingHeader;
use oblikovati_api::wire::PanelControlSpec;

pub(super) fn group(pen: &mut PanelPen, control: &PanelControlSpec) {
    if !control.title.is_empty() {
        pen.ui.plain_text(&control.title);
        pen.ui.separator();
    }
    pen.draw_all(control.children.as_deref().unwrap_or_default());
}

pub(super) fn accordion(pen: &mut PanelPen, control: &PanelControlSpec) {
    let title = match control.title.is_empty() {
        true => &control.text,
        false => &control.title,
    };
    // The person opens and closes the section; the value of the add-in is only its first state.
    let open = CollapsingHeader::new(format!("{title}###section"))
        .default_open(!control.collapsed)
        .build(pen.ui);
    let state = Some(open);
    crate::accessibility::record_last_item_checked(pen.ui, Role::Button, title, true, state);
    if open {
        pen.draw_all(control.children.as_deref().unwrap_or_default());
    }
}

pub(super) fn tabs(pen: &mut PanelPen, control: &PanelControlSpec) {
    let Some(_bar) = pen.ui.tab_bar("##tabs") else {
        return;
    };
    for (index, page) in control.children.iter().flatten().enumerate() {
        let caption = [&page.title, &page.text, &page.id];
        let caption = caption.into_iter().find(|text| !text.is_empty());
        let caption = caption.map_or("Page", String::as_str);
        let Some(_page) = pen.ui.page_tab(format!("{caption}##{index}")) else {
            continue;
        };
        // The tab already shows the title of the page.
        match page.children.as_deref() {
            Some(children) if page.columns.is_none() => pen.draw_all(children),
            _ => pen.draw(page),
        }
    }
}

pub(super) fn grid(pen: &mut PanelPen, control: &PanelControlSpec) {
    let children = control.children.as_deref().unwrap_or_default();
    let tracks = control.columns.as_deref().unwrap_or_default();
    let cells = place_cells(children, tracks.len());
    let texts = text_widths(pen, children, &cells, tracks.len());
    let gap = control.column_gap as f32;
    let widths = track_widths(tracks, &texts, pen.width, gap);
    let full = std::mem::replace(&mut pen.width, 0.);
    let [left, mut top] = pen.ui.cursor_pos();
    let last = cells.iter().map(|cell| cell.row).max();
    for row in 0..=last.unwrap_or(0) {
        let height = draw_grid_row(pen, children, &cells, (&widths, gap), [left, top], row);
        top += height + control.row_gap as f32;
    }
    pen.width = full;
    crate::widget_abi::cursor_position(pen.ui, [left, top]);
    // ImGui needs an item at the end, or the window does not grow with the cells.
    crate::widget_abi::dummy(pen.ui, [0., 0.]);
}

/// Draw the cells that start in `row` and return the height of the tallest one.
fn draw_grid_row(
    pen: &mut PanelPen,
    children: &[PanelControlSpec],
    cells: &[PlacedCell],
    (widths, gap): (&[f32], f32),
    [left, top]: [f32; 2],
    row: usize,
) -> f32 {
    let mut height = 0_f32;
    for cell in cells.iter().filter(|cell| cell.row == row) {
        let before: f32 = widths[..cell.column].iter().map(|width| width + gap).sum();
        let own = &widths[cell.column..cell.column + cell.columns];
        pen.width = own.iter().sum::<f32>() + gap * (own.len() - 1) as f32;
        crate::widget_abi::cursor_position(pen.ui, [left + before, top]);
        let _id = pen.ui.push_id_usize(cell.child);
        pen.ui.group(|| pen.draw(&children[cell.child]));
        height = height.max(pen.ui.item_rect_size()[1] / cell.rows as f32);
    }
    height
}

/// The text width of each column; it is the width of a column with automatic size.
fn text_widths(
    pen: &PanelPen,
    children: &[PanelControlSpec],
    cells: &[PlacedCell],
    columns: usize,
) -> Vec<f32> {
    let mut widths = vec![0_f32; columns.max(1)];
    for cell in cells.iter().filter(|cell| cell.columns == 1) {
        let child = &children[cell.child];
        let text = [&child.text, &child.title, &child.value]
            .map(|text| pen.ui.calc_text_size(text)[0])
            .into_iter()
            .fold(0., f32::max);
        widths[cell.column] = widths[cell.column].max(text + 2. * pen.ui.frame_height());
    }
    widths
}
