// SPDX-License-Identifier: GPL-2.0-only
//! The dialogs' file list: its rows, their order, and how they are chosen, one or several.
use super::file_multi_select::SelectionKeys;
use super::folder_browser::file_rows::{FileCell, RowHit, cell_row, details_heading, details_row};
use super::folder_browser::{FileFilter, FileListView, FolderBrowser, listed};
use crate::accessible_controls::AccessibleControls;
use crate::application::file_system::FolderEntry;
use imgui::{MouseButton, Ui};

const ROW_MENU: &str = "##file-row-menu";
const RECTANGLE_FILL: [f32; 4] = [0.3, 0.55, 0.9, 0.25];
const RECTANGLE_EDGE: [f32; 4] = [0.3, 0.55, 0.9, 0.9];
/// A press that travels less than this is a click on nothing, not a rectangle.
const DRAG_REACH: f32 = 4.;

/// What happened in the list this frame.
#[derive(Default)]
pub(super) struct ListingOutcome {
    pub chosen: Option<String>,
    pub entered: Option<String>,
}
/// What a row's menu or a double-click asks of the dialog; it takes these once.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) enum FileRequest {
    #[default]
    None,
    Open(String),
    Properties(String),
}
/// A grid view's next cell shares the row while it still fits.
fn continue_the_grid(ui: &Ui, view: FileListView) {
    let Some(cell) = FileCell::of_view(view) else {
        return;
    };
    let next_end = ui.item_rect_max()[0] + ui.clone_style().item_spacing[0] + cell.size[0];
    if cell.size[0] > 0. && next_end < ui.window_pos()[0] + ui.window_content_region_max()[0] {
        ui.same_line();
    }
}
impl FolderBrowser {
    pub(super) fn sorted_rows(&self, filter: FileFilter<'_>) -> Vec<&FolderEntry> {
        let rows = self.listing.as_deref().unwrap_or_default();
        let mut shown: Vec<&FolderEntry> = rows.iter().filter(|row| listed(row, filter)).collect();
        if let Some(descending) = self.size_order_descending {
            shown.sort_by_key(|row| !row.is_folder);
            let files = shown.iter().filter(|row| row.is_folder).count();
            shown[files..].sort_by_key(|row| row.size);
            if descending {
                shown[files..].reverse();
            }
        }
        shown
    }
    /// The first press on Size lists the largest first; each after that turns the order round.
    fn toggle_size_order(&mut self) {
        self.size_order_descending = Some(self.size_order_descending != Some(true));
    }
    pub(super) fn listing_rows(&mut self, ui: &Ui, filter: FileFilter<'_>) -> ListingOutcome {
        let mut outcome = ListingOutcome::default();
        let total = self.listing_height(ui);
        ui.group(|| {
            let top = ui.cursor_screen_pos()[1];
            if self.view == FileListView::Details {
                self.listing_headings(ui);
            }
            let used = ui.cursor_screen_pos()[1] - top;
            ui.child_window("##folder-listing")
                .size([0., (total - used).max(60.)])
                .border(true)
                // A press on empty space starts a selection rectangle.
                .flags(imgui::WindowFlags::NO_MOVE)
                .build(|| self.listing_contents(ui, filter, &mut outcome));
        });
        outcome
    }
    fn listing_headings(&mut self, ui: &Ui) {
        let height = ui.text_line_height() + 2. * ui.clone_style().window_padding[1];
        ui.child_window("##folder-list-headings")
            .size([0., height])
            .border(true)
            .flags(
                imgui::WindowFlags::NO_MOVE
                    | imgui::WindowFlags::NO_SCROLLBAR
                    | imgui::WindowFlags::NO_SCROLL_WITH_MOUSE,
            )
            .build(|| {
                if details_heading(ui, self.size_order_descending) {
                    self.toggle_size_order();
                }
            });
    }
    fn listing_contents(&mut self, ui: &Ui, filter: FileFilter<'_>, outcome: &mut ListingOutcome) {
        if let Err(cause) = &self.listing {
            ui.muted_text(cause);
            return;
        }
        let rows: Vec<FolderEntry> = self.sorted_rows(filter).into_iter().cloned().collect();
        let mut over_a_row = false;
        let mut boxes = Vec::with_capacity(rows.len());
        for row in &rows {
            let hit = self.file_row(ui, row);
            boxes.push((row.name.clone(), hit.minimum, hit.maximum));
            over_a_row |= hit.hovered;
            self.row_actions(ui, row, (hit.chosen, hit.hovered), filter, outcome);
            continue_the_grid(ui, self.view);
        }
        let menu_bounds = self.list.row_menu_bounds;
        self.list.row_menu_bounds = self.row_menu(ui);
        let only = self.selection_rectangle(ui, over_a_row, &boxes, menu_bounds);
        outcome.chosen = only.or(outcome.chosen.take());
    }
    fn row_actions(
        &mut self,
        ui: &Ui,
        row: &FolderEntry,
        (chosen, hovered): (bool, bool),
        filter: FileFilter<'_>,
        outcome: &mut ListingOutcome,
    ) {
        if hovered && ui.is_mouse_double_clicked(MouseButton::Left) {
            return self.activate_row(row, outcome);
        }
        if hovered && ui.is_mouse_clicked(MouseButton::Right) && !row.is_folder {
            self.list.menu_row = Some(row.name.clone());
            ui.open_popup(ROW_MENU);
        }
        if chosen {
            self.select_with_keys((row, SelectionKeys::held(ui)), filter, outcome);
        }
    }

    fn select_with_keys(
        &mut self,
        (row, keys): (&FolderEntry, SelectionKeys),
        filter: FileFilter<'_>,
        outcome: &mut ListingOutcome,
    ) {
        if keys.extends() && !row.is_folder {
            outcome.chosen = self.extend_selection(&row.name, keys, filter);
        } else {
            self.select_clicked_row(row, outcome);
        }
    }

    fn activate_row(&mut self, row: &FolderEntry, outcome: &mut ListingOutcome) {
        if row.is_folder {
            outcome.entered = Some(row.name.clone());
        } else {
            self.request = FileRequest::Open(row.name.clone());
        }
    }

    fn select_clicked_row(&mut self, row: &FolderEntry, outcome: &mut ListingOutcome) {
        self.several.clear();
        if !row.is_folder {
            self.folder_highlight = None;
            outcome.chosen = Some(row.name.clone());
        } else if self.folders_select_first {
            self.selected = None;
            self.folder_highlight = Some(row.name.clone());
        } else {
            outcome.entered = Some(row.name.clone());
        }
    }
    fn row_menu(&mut self, ui: &Ui) -> Option<([f32; 2], [f32; 2])> {
        let _menu = ui.popup_menu(ROW_MENU)?;
        let name = self.list.menu_row.clone()?;
        let origin = ui.window_pos();
        let size = ui.window_size();
        if ui.menu_row("Open") {
            self.request = FileRequest::Open(name.clone());
        }
        for listed in ["Copy", "Rename"] {
            let _muted = ui.begin_disabled(true);
            ui.menu_row(listed);
        }
        if self.show_file_properties && ui.menu_row("Properties") {
            self.request = FileRequest::Properties(name);
        }
        Some((origin, size))
    }
    /// A drag from empty list space chooses what it crosses; a click there chooses nothing.
    fn selection_rectangle(
        &mut self,
        ui: &Ui,
        over_a_row: bool,
        boxes: &[(String, [f32; 2], [f32; 2])],
        menu_bounds: Option<([f32; 2], [f32; 2])>,
    ) -> Option<String> {
        let ptr = ui.io().mouse_pos;
        if self.starts_drag(ui, (ptr, over_a_row), boxes, menu_bounds) {
            self.list.rectangle_start = Some(ptr);
        }
        let (low, high) = rect_bounds(self.list.rectangle_start?, ptr);
        if ui.is_mouse_down(MouseButton::Left) {
            paint_selection_rect(ui, low, high);
            return None;
        }
        self.finish_selection_rectangle(low, high, boxes)
    }
    fn starts_drag(
        &self,
        ui: &Ui,
        (ptr, over_a_row): ([f32; 2], bool),
        boxes: &[(String, [f32; 2], [f32; 2])],
        menu_bounds: Option<([f32; 2], [f32; 2])>,
    ) -> bool {
        let hit_row = over_a_row || boxes.iter().any(|(_, l, h)| point_in_rect(ptr, *l, *h));
        let outside_menu =
            menu_bounds.is_some_and(|(o, s)| !point_in_rect(ptr, o, [o[0] + s[0], o[1] + s[1]]));
        let allow = imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_POPUP;
        let in_list =
            ui.is_window_hovered() || (outside_menu && ui.is_window_hovered_with_flags(allow));
        in_list && !hit_row && ui.is_mouse_clicked(MouseButton::Left)
    }
    fn finish_selection_rectangle(
        &mut self,
        low: [f32; 2],
        high: [f32; 2],
        boxes: &[(String, [f32; 2], [f32; 2])],
    ) -> Option<String> {
        self.list.rectangle_start = None;
        self.folder_highlight = None;
        if (high[0] - low[0]).max(high[1] - low[1]) < DRAG_REACH {
            return self.choose_files(Vec::new());
        }
        let crossed = boxes
            .iter()
            .filter(|(_, mn, mx)| rects_overlap(low, high, *mn, *mx))
            .map(|(name, _, _)| name.clone())
            .collect();
        self.choose_files(crossed)
    }
    fn file_row(&self, ui: &Ui, row: &FolderEntry) -> RowHit {
        let highlighted = self.is_row_highlighted(&row.name);
        match (self.view, FileCell::of_view(self.view)) {
            (FileListView::Details, _) => details_row(ui, row, highlighted),
            (_, Some(cell)) => {
                let path = super::folder_browser::full_path(&self.folder, &row.name);
                RowHit::current(
                    ui,
                    cell_row(ui, row, highlighted, cell, self.file_pictures.get(&path)),
                )
            }
            (_, None) => {
                let label = super::folder_browser::row_label(row);
                RowHit::current(
                    ui,
                    crate::widget_abi::dialog_selectable(ui, &label, highlighted),
                )
            }
        }
    }

    fn is_row_highlighted(&self, name: &str) -> bool {
        self.selected.as_deref() == Some(name)
            || self.folder_highlight.as_deref() == Some(name)
            || self.several.iter().any(|item| item == name)
    }
    /// The files a view needs a stored picture of, in the order it lists them.
    pub(crate) fn listed_for_pictures(&self, filter: FileFilter<'_>) -> Vec<String> {
        if !self.view.shows_pictures() {
            return Vec::new();
        }
        self.sorted_rows(filter)
            .into_iter()
            .filter(|row| !row.is_folder)
            .map(|row| super::folder_browser::full_path(&self.folder, &row.name))
            .collect()
    }
    /// Remember a file's stored picture for the rows that show one.
    pub(crate) fn note_file_picture(
        &mut self,
        path: &str,
        picture: Option<&crate::GuiPreviewImage>,
    ) {
        if let Some(picture) = picture {
            self.file_pictures.insert(path.to_owned(), picture.clone());
        }
    }
    /// A dialog opened again starts with nothing chosen, and reads the pictures again: a file
    /// may have been saved since.
    pub(crate) fn begin_showing(&mut self) {
        self.file_pictures.clear();
        self.folder_highlight = None;
        self.several.clear();
    }
    /// What a double-click or a row's menu asked for, once.
    pub(crate) fn take_request(&mut self) -> FileRequest {
        std::mem::take(&mut self.request)
    }
    /// Show a file as chosen, as when a dialog comes back to the one it last opened.
    pub(crate) fn select_file(&mut self, name: &str) {
        self.selected = Some(name.to_owned());
    }
    /// The names a rectangle chose; empty when one file, or none, is chosen.
    pub(crate) fn several_selected(&self) -> &[String] {
        &self.several
    }
    /// The file a click chose, while the list still shows it chosen.
    pub(crate) fn selected_file(&self) -> Option<&str> {
        self.selected.as_deref()
    }
    /// The folder row a click chose, or the one just left through Up.
    pub(crate) fn highlighted_folder(&self) -> Option<&str> {
        self.folder_highlight.as_deref()
    }
    /// A chosen folder's row becomes the shown folder; example: Open on a highlighted folder.
    pub(crate) fn enter_highlighted_folder(&mut self) -> bool {
        let Some(name) = self.folder_highlight.take() else {
            return false;
        };
        self.navigate(&name);
        true
    }
}

fn rect_bounds(a: [f32; 2], b: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    (
        [a[0].min(b[0]), a[1].min(b[1])],
        [a[0].max(b[0]), a[1].max(b[1])],
    )
}

fn point_in_rect(p: [f32; 2], low: [f32; 2], high: [f32; 2]) -> bool {
    (0..2).all(|axis| p[axis] >= low[axis] && p[axis] < high[axis])
}

fn rects_overlap(a_low: [f32; 2], a_high: [f32; 2], b_low: [f32; 2], b_high: [f32; 2]) -> bool {
    b_low[0] < a_high[0] && b_high[0] > a_low[0] && b_low[1] < a_high[1] && b_high[1] > a_low[1]
}

fn paint_selection_rect(ui: &Ui, low: [f32; 2], high: [f32; 2]) {
    let list = ui.get_window_draw_list();
    list.add_rect(low, high, RECTANGLE_FILL)
        .filled(true)
        .build();
    list.add_rect(low, high, RECTANGLE_EDGE).build();
}
