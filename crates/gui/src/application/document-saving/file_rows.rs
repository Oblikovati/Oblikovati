// SPDX-License-Identifier: GPL-2.0-only
//! How a file dialog's list draws one entry, by the view it is in.
use super::{FileListView, row_label};
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::FolderEntry;
use crate::application::home_recent_documents::recent_rows::fit_recent_cell;
use crate::declarative::preview_picture::draw_preview_cells;
use imgui::Ui;
use std::path::Path;

const DATE_COLUMN: f32 = 190.;
const TYPE_COLUMN: f32 = 370.;
const SIZE_COLUMN: f32 = 450.;
const TILE_HEIGHT: f32 = 44.;
const PICTURE_IN_ROW: f32 = 40.;
const CELL_GAP: f32 = 4.;

pub(in super::super) fn size_heading_label(size_order_descending: Option<bool>) -> &'static str {
    match size_order_descending {
        Some(true) => "Size v",
        Some(false) => "Size ^",
        None => "Size",
    }
}

/// True when a press landed on the Size heading.
pub(in super::super) fn details_heading(ui: &Ui, size_order_descending: Option<bool>) -> bool {
    ui.plain_text("Name");
    ui.same_line_with_pos(DATE_COLUMN);
    ui.plain_text("Date modified");
    ui.same_line_with_pos(TYPE_COLUMN);
    ui.plain_text("Type");
    ui.same_line_with_pos(SIZE_COLUMN);
    ui.small_push_button(size_heading_label(size_order_descending))
}
pub(in super::super) fn details_row(ui: &Ui, row: &FolderEntry, highlighted: bool) -> RowHit {
    let hit = detail_name(ui, row, highlighted);
    ui.same_line_with_pos(DATE_COLUMN);
    ui.muted_text(modified_text(row));
    ui.same_line_with_pos(TYPE_COLUMN);
    ui.muted_text(entry_type(row));
    if !row.is_folder {
        ui.same_line_with_pos(SIZE_COLUMN);
        ui.muted_text(format!("{} B", row.size));
    }
    hit
}
fn detail_name(ui: &Ui, row: &FolderEntry, highlighted: bool) -> RowHit {
    let _id = ui.push_id(&row.name);
    let position = ui.cursor_screen_pos();
    let chosen = crate::widget_abi::dialog_selectable(ui, "##file", highlighted);
    let hit = RowHit::current(ui, chosen);
    record_entry(ui, row, highlighted);
    if ui.is_item_visible() {
        draw_detail_name_text(ui, row, position, hit.hovered);
    }
    hit
}

fn draw_detail_name_text(ui: &Ui, row: &FolderEntry, position: [f32; 2], hovered: bool) {
    let name = row_label(row);
    let date_x = ui.window_pos()[0] + DATE_COLUMN;
    let width = date_x - position[0] - ui.clone_style().item_spacing[0];
    let shown = fit_recent_cell(&name, width, |text| ui.calc_text_size(text)[0]);
    let color = ui.style_color(imgui::StyleColor::Text);
    ui.get_window_draw_list().add_text(position, color, &shown);
    if hovered && name != shown && ui.io().mouse_pos[0] < date_x {
        ui.tip_text(&name);
    }
}
pub(in super::super) struct RowHit {
    pub chosen: bool,
    pub hovered: bool,
    pub minimum: [f32; 2],
    pub maximum: [f32; 2],
}
impl RowHit {
    /// Captures hover and bounding-rectangle state for the most recently submitted file row.
    pub fn current(ui: &Ui, chosen: bool) -> Self {
        Self {
            chosen,
            hovered: ui.is_item_hovered(),
            minimum: ui.item_rect_min(),
            maximum: ui.item_rect_max(),
        }
    }
}
/// How a picture view lays out one file: its size, the picture's side, and where the name goes.
/// A width of zero takes the row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct FileCell {
    pub size: [f32; 2],
    picture: f32,
    name_beside: bool,
    /// Whether a second line gives the file's type and size.
    described: bool,
}
impl FileCell {
    /// The view's cell; the List and Details views have rows instead.
    pub(in super::super) fn of_view(view: FileListView) -> Option<Self> {
        let cell = |size, picture, name_beside, described| Self {
            size,
            picture,
            name_beside,
            described,
        };
        match view {
            FileListView::ExtraLargeIcons => Some(cell([148., 132.], 108., false, false)),
            FileListView::LargeIcons => Some(cell([116., 100.], 76., false, false)),
            FileListView::MediumIcons => Some(cell([96., 72.], 48., false, false)),
            FileListView::SmallIcons => Some(cell([200., 22.], 18., true, false)),
            FileListView::Tiles => Some(cell([250., TILE_HEIGHT], PICTURE_IN_ROW, true, true)),
            FileListView::Content => Some(cell([0., TILE_HEIGHT], PICTURE_IN_ROW, true, true)),
            FileListView::List | FileListView::Details => None,
        }
    }
}
/// The name is a drawing on the row, thus the row must tell it to the accessibility tree.
fn record_entry(ui: &Ui, row: &FolderEntry, highlighted: bool) {
    if ui.is_item_visible() {
        let role = crate::GuiAccessibleRole::ListItem;
        let name = row_label(row);
        crate::accessibility::record_last_item_checked(ui, role, &name, true, Some(highlighted));
    }
}
/// Keep every tile in the layout, drawing pictures only where the listing can show them.
pub(in super::super) fn cell_row(
    ui: &Ui,
    row: &FolderEntry,
    highlighted: bool,
    cell: FileCell,
    picture: Option<&crate::GuiPreviewImage>,
) -> bool {
    let chosen = ui
        .choice_row_config(format!("##cell-{}", row.name))
        .flags(imgui::SelectableFlags::DONT_CLOSE_POPUPS)
        .selected(highlighted)
        .size(cell.size)
        .build();
    record_entry(ui, row, highlighted);
    if ui.is_item_visible() {
        draw_cell_contents(ui, row, cell, picture);
    }
    chosen
}

fn draw_cell_contents(
    ui: &Ui,
    row: &FolderEntry,
    cell: FileCell,
    picture: Option<&crate::GuiPreviewImage>,
) {
    let (minimum, maximum) = (ui.item_rect_min(), ui.item_rect_max());
    if let Some(picture) = picture {
        draw_preview_cells(ui, picture, minimum, [cell.picture; 2]);
    }
    let name_at = if cell.name_beside {
        [minimum[0] + cell.picture + CELL_GAP, minimum[1]]
    } else {
        [minimum[0], minimum[1] + cell.picture + CELL_GAP]
    };
    draw_cell_labels(ui, row, cell.described, (minimum, maximum, name_at));
}

fn draw_cell_labels(
    ui: &Ui,
    row: &FolderEntry,
    described: bool,
    (min, max, name_at): ([f32; 2], [f32; 2], [f32; 2]),
) {
    let list = ui.get_window_draw_list();
    list.with_clip_rect_intersect(min, max, || {
        let color = ui.style_color(imgui::StyleColor::Text);
        list.add_text(name_at, color, row_label(row));
        if described {
            let muted = ui.style_color(imgui::StyleColor::TextDisabled);
            let line = [name_at[0], name_at[1] + ui.text_line_height_with_spacing()];
            list.add_text(line, muted, format!("{} {} B", entry_type(row), row.size));
        }
    });
}
pub(super) fn entry_type(row: &FolderEntry) -> &'static str {
    if row.is_folder {
        return "Folder";
    }
    match Path::new(&row.name)
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some("opd") => "Part",
        Some("oad") => "Assembly",
        Some("odd") => "Drawing",
        Some("ord") => "Presentation",
        _ => "File",
    }
}
fn modified_text(row: &FolderEntry) -> String {
    row.modified
        .map_or_else(String::new, crate::application::file_system::timestamp_text)
}

#[cfg(test)]
mod tests {
    use super::size_heading_label;

    #[test]
    fn size_heading_label_reflects_sort_direction() {
        assert_eq!(size_heading_label(None), "Size");
        assert_eq!(size_heading_label(Some(true)), "Size v");
        assert_eq!(size_heading_label(Some(false)), "Size ^");
    }
}
