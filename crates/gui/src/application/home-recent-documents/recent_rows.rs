// SPDX-License-Identifier: GPL-2.0-only
//! The rows and cards of the recent list, with their checks, menus and pins.
use super::recent_view::{HeaderCheck, SortField, cell_text};
use super::{GuiRecentAction, GuiRecentDocument, HomeWorkspace};
use crate::GuiShellAction;
use crate::accessible_controls::AccessibleControls;
use crate::application::workspace_layout::browser_view::match_start;
use crate::declarative::accessible_values::name_hidden_caption;
use imgui::Ui;

#[path = "recent_cards.rs"]
mod recent_cards;
#[path = "recent_cell_text.rs"]
mod recent_cell_text;
#[path = "recent_checkbox.rs"]
mod recent_checkbox;
#[path = "recent_list_layout.rs"]
mod recent_list_layout;
pub(crate) use recent_cell_text::fit_recent_cell;
use recent_cell_text::{fit_recent_timestamp, recent_date, reveal_full_cell, visible_source_text};
use recent_checkbox::checkbox;
use recent_list_layout::RecentListLayout;

const CHECK_COLUMN: f32 = 28.;
/// Give the type icon space before the filename.
const KIND_COLUMN: f32 = 22.;
const ACTION_GAP: f32 = 4.;
const NOT_AVAILABLE: &str = "This command is not available in this build.";
pub(super) fn open_action(path: &str) -> GuiShellAction {
    GuiShellAction::OpenDocument(oblikovati_api::wire::OpenDocumentArgs {
        full_document_name: path.to_owned(),
        ..Default::default()
    })
}
fn remove_action(path: &str) -> GuiShellAction {
    GuiShellAction::Recent(GuiRecentAction::Remove(path.to_owned()))
}
pub(super) fn metadata_cell(ui: &Ui, full: &str, shown: &str) {
    ui.plain_text(shown);
    reveal_full_cell(ui, full, shown);
}

fn list_dates_need_short_format(
    layout: RecentListLayout,
    rows: &[&GuiRecentDocument],
    measure: impl Fn(&str) -> f32,
) -> bool {
    [SortField::Modified, SortField::Opened]
        .into_iter()
        .any(|field| {
            layout.width(field) > 0.
                && rows
                    .iter()
                    .any(|row| measure(cell_text(row, field)) > layout.metadata_width(field))
        })
}
pub(super) fn accent_row(ui: &Ui, height: f32, width: f32) {
    let [x, y] = ui.cursor_screen_pos();
    let color = ui.style_color(imgui::StyleColor::Header);
    ui.get_window_draw_list()
        .add_rect([x, y], [x + width, y + height], color)
        .filled(true)
        .build();
}
impl HomeWorkspace {
    /// Above the list while anything is checked, in list and grid alike.
    pub(super) fn selected_actions(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if self.checks.paths.is_empty() {
            return;
        }
        if ui.push_button("Open Selected") {
            self.open_selected(actions);
        }
        ui.same_line();
        if ui.push_button("Remove Selected") {
            self.remove_selected(actions);
        }
    }
    fn open_selected(&mut self, actions: &mut Vec<GuiShellAction>) {
        actions.extend(self.checks.paths.iter().map(|path| open_action(path)));
        self.checks.paths.clear();
    }
    fn remove_selected(&mut self, actions: &mut Vec<GuiShellAction>) {
        actions.extend(self.checks.paths.iter().map(|path| remove_action(path)));
        self.checks.paths.clear();
    }
    pub(super) fn list(
        &mut self,
        ui: &Ui,
        rows: &[&GuiRecentDocument],
        actions: &mut Vec<GuiShellAction>,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        let layout = RecentListLayout::for_columns(ui, &self.columns.shown);
        let date_only =
            list_dates_need_short_format(layout, rows, |text| ui.calc_text_size(text)[0]);
        self.list_header(ui, rows, layout);
        ui.separator();
        for row in rows {
            self.list_row(ui, row, (layout, date_only), actions, icons);
        }
    }
    fn list_header(&mut self, ui: &Ui, rows: &[&GuiRecentDocument], layout: RecentListLayout) {
        draw_header_bg(ui);
        self.header_select_all(ui, rows);
        self.header_cell(ui, SortField::Name, CHECK_COLUMN + KIND_COLUMN, layout);
        let mut x = CHECK_COLUMN + KIND_COLUMN + layout.width(SortField::Name);
        for column in self.columns.shown.clone() {
            let width = layout.width(column);
            if width > 0. {
                self.header_cell(ui, column, x, layout);
                x += width;
            }
        }
    }
    fn header_select_all(&mut self, ui: &Ui, rows: &[&GuiRecentDocument]) {
        let state = self.checks.header(rows);
        let mut all = state == HeaderCheck::All;
        let disabled = ui.begin_disabled(rows.is_empty());
        let name = name_hidden_caption("Select all recent documents");
        if checkbox(ui, "##recent-all", &mut all, state == HeaderCheck::Partial) {
            self.checks.toggle_header(rows);
        }
        if state == HeaderCheck::Partial {
            crate::declarative::accessible_values::record_last_value(
                ui,
                crate::GuiAccessibleRole::CheckBox,
                "Select all recent documents",
                "partial",
                !rows.is_empty(),
            );
        }
        drop(name);
        drop(disabled);
    }
    /// A header chooses the sort; the active one carries the direction at its right edge.
    fn header_cell(&mut self, ui: &Ui, column: SortField, x: f32, layout: RecentListLayout) {
        ui.same_line_with_pos(x);
        let marked = self.sort.field == column;
        let label = match marked {
            true => format!("{} {}", column.label(), self.sort.mark()),
            false => column.label().to_owned(),
        };
        let width = layout.width(column) - layout.spacing - layout.frame_padding;
        let shown = fit_recent_cell(&label, width, |t| ui.calc_text_size(t)[0]);
        if draw_header_button(ui, column.label(), &shown, marked) {
            self.sort.choose(column);
        }
        reveal_full_cell(ui, &label, &shown);
    }
    fn list_row(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        (layout, date_only): (RecentListLayout, bool),
        actions: &mut Vec<GuiShellAction>,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        let hovered = self.note_row_hover(ui);
        self.draw_row_leading(ui, row, hovered, icons);
        self.name_cell(ui, row, layout, actions);
        let end_x = draw_row_metadata_columns(ui, row, &self.columns.shown, (layout, date_only));
        ui.same_line_with_pos(end_x + ACTION_GAP);
        self.row_menu_when_shown(ui, row, hovered, actions);
    }
    fn draw_row_leading(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        hovered: bool,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        let checked = self.checks.contains(&row.path);
        if checked || hovered {
            accent_row(ui, ui.frame_height(), ui.content_region_avail()[0]);
        }
        self.row_check(ui, row, checked);
        ui.same_line_with_pos(CHECK_COLUMN);
        draw_doc_kind_icon(ui, row.kind, icons);
        ui.same_line_with_pos(CHECK_COLUMN + KIND_COLUMN);
    }
    fn row_check(&mut self, ui: &Ui, row: &GuiRecentDocument, mut box_state: bool) {
        let _name = name_hidden_caption(&format!("Select {}", row.name));
        if checkbox(ui, &format!("##check-{}", row.path), &mut box_state, false) {
            self.checks.set(&row.path, box_state);
        }
    }
    fn name_cell(
        &self,
        ui: &Ui,
        row: &GuiRecentDocument,
        layout: RecentListLayout,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let width = layout.width(SortField::Name) - layout.spacing - layout.frame_padding;
        let shown = fit_recent_cell(&row.name, width, |text| ui.calc_text_size(text)[0]);
        self.mark_matching_text(ui, visible_source_text(&shown, &row.name));
        let _bg = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
        let _bw = ui.push_style_var(imgui::StyleVar::FrameBorderSize(0.));
        let _weight = crate::ui_scale::ui_medium_font(ui);
        if ui.push_button(format!("{shown}###open-{}", row.path)) {
            actions.push(open_action(&row.path));
        }
        reveal_full_cell(ui, &row.name, &shown);
    }
    /// A row under the pointer shows its trailing control; an open menu keeps it there.
    fn row_menu_when_shown(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        hovered: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if hovered || self.menu_row.as_deref() == Some(&row.path) {
            self.row_menu(ui, row, actions);
        } else {
            ui.dummy([0., ui.frame_height()]);
        }
    }
    /// The row about to be drawn: its whole width counts, including its plain text cells.
    fn note_row_hover(&mut self, ui: &Ui) -> bool {
        let [x, y] = ui.cursor_screen_pos();
        let width = ui.content_region_avail()[0];
        ui.is_mouse_hovering_rect([x, y], [x + width, y + ui.frame_height()])
    }
    /// The part of a name the applied search found, lit behind the name about to be drawn.
    fn mark_matching_text(&self, ui: &Ui, name: &str) {
        let Some((before, matched)) = self.match_slices(name) else {
            return;
        };
        let [x, y] = ui.cursor_screen_pos();
        let pad = ui.clone_style().frame_padding;
        let left = x + pad[0] + ui.calc_text_size(before)[0];
        let right = left + ui.calc_text_size(matched)[0];
        let bounds = [left, y + pad[1], right, y + ui.frame_height() - pad[1]];
        paint_search_highlight(ui, matched, bounds);
    }
    fn match_slices<'a>(&self, name: &'a str) -> Option<(&'a str, &'a str)> {
        let start = (!self.applied.is_empty())
            .then(|| match_start(name, &self.applied))
            .flatten()?;
        Some((
            name.get(..start)?,
            name.get(start..start + self.applied.len())?,
        ))
    }
    pub(super) fn row_menu(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let id = format!("##actions-{}", row.path);
        if ui.push_button(format!("...##actions-button-{}", row.path)) {
            ui.open_popup(&id);
            self.menu_row = Some(row.path.clone());
        }
        let Some(_popup) = ui.popup_menu(&id) else {
            if self.menu_row.as_deref() == Some(&row.path) {
                self.menu_row = None;
            }
            return;
        };
        self.draw_row_menu_items(ui, row, actions);
    }
    fn draw_row_menu_items(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.checks.paths.is_empty() {
            self.single_row_items(ui, row, actions);
        } else {
            self.multi_row_items(ui, actions);
        }
    }
    fn multi_row_items(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if ui.menu_row("Open Selected") {
            self.open_selected(actions);
        }
        if ui.menu_row("Remove Selected") {
            self.remove_selected(actions);
        }
    }
    /// The quick opening mode a kind offers; both are named but not yet carried out by Open.
    fn kind_specific_item(&self, ui: &Ui, row: &GuiRecentDocument) {
        let label = match row.kind {
            crate::GuiTemplateKind::Assembly => "Open Express",
            crate::GuiTemplateKind::Drawing => "Defer Open",
            _ => return,
        };
        ui.menu_row_config(label).enabled(false).build();
        if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
            ui.tip_text(NOT_AVAILABLE);
        }
    }
    fn single_row_items(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if ui.menu_row("Open") {
            actions.push(open_action(&row.path));
        }
        if ui.menu_row("Open with options") {
            self.open_options.request(row);
        }
        self.kind_specific_item(ui, row);
        self.single_row_tail_items(ui, row, actions);
    }
    fn single_row_tail_items(
        &mut self,
        ui: &Ui,
        row: &GuiRecentDocument,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if ui.menu_row("Remove from Recent") {
            actions.push(remove_action(&row.path));
        }
        draw_unavailable_folder_items(ui);
        if ui.menu_row("Document Properties") {
            self.request_properties(&row.path);
        }
    }
}

fn draw_header_bg(ui: &Ui) {
    let [x0, y0] = ui.cursor_screen_pos();
    let avail_w = ui.content_region_avail()[0];
    let header_h = ui.frame_height() + 4.;
    ui.get_window_draw_list()
        .add_rect(
            [x0, y0 - 2.],
            [x0 + avail_w, y0 + header_h - 2.],
            crate::theme::surface_subtle(ui),
        )
        .filled(true)
        .build();
}

fn draw_header_button(ui: &Ui, id: &str, shown: &str, marked: bool) -> bool {
    let ink = if marked {
        ui.style_color(imgui::StyleColor::Text)
    } else {
        crate::theme::text_secondary(ui)
    };
    let _bg = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
    let _bw = ui.push_style_var(imgui::StyleVar::FrameBorderSize(0.));
    let _ink = ui.push_style_color(imgui::StyleColor::Text, ink);
    let _weight = crate::ui_scale::ui_medium_font(ui);
    ui.push_button(format!("{shown}###header-{id}"))
}

fn draw_doc_kind_icon(ui: &Ui, kind: crate::GuiTemplateKind, icons: &crate::icons::GuiRibbonIcons) {
    let glyph = crate::icons::document_glyph(kind);
    let texture = imgui::TextureId::new(icons.key(glyph, crate::icons::IconSize::Small).raw());
    imgui::Image::new(texture, [16.; 2]).build(ui);
}

fn draw_row_metadata_columns(
    ui: &Ui,
    row: &GuiRecentDocument,
    columns: &[SortField],
    (layout, date_only): (RecentListLayout, bool),
) -> f32 {
    let mut x = CHECK_COLUMN + KIND_COLUMN + layout.width(SortField::Name);
    for &column in columns {
        let width = layout.width(column);
        if width > 0. {
            let meta = (x, layout.metadata_width(column), date_only);
            draw_metadata_column(ui, row, column, meta);
            x += width;
        }
    }
    x
}

fn draw_metadata_column(
    ui: &Ui,
    row: &GuiRecentDocument,
    column: SortField,
    (x, meta_w, date_only): (f32, f32, bool),
) {
    ui.same_line_with_pos(x);
    let full = cell_text(row, column);
    let ts = matches!(column, SortField::Modified | SortField::Opened);
    let _num = (column == SortField::Size).then(|| crate::ui_scale::numeric_font(ui));
    if ts && !date_only {
        return metadata_cell(ui, full, full);
    }
    let text = if ts { recent_date(full) } else { full };
    let shown = fit_recent_cell(text, meta_w, |t| ui.calc_text_size(t)[0]);
    if column == SortField::Size {
        ui.same_line_with_pos(x + (meta_w - ui.calc_text_size(&shown)[0]).max(0.));
    }
    metadata_cell(ui, full, &shown);
}

fn draw_unavailable_folder_items(ui: &Ui) {
    for label in ["Open Containing Folder", "Explore Containing Folder"] {
        ui.menu_row_config(label).enabled(false).build();
        if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
            ui.tip_text(NOT_AVAILABLE);
        }
    }
}

fn paint_search_highlight(ui: &Ui, matched: &str, [left, top, right, bottom]: [f32; 4]) {
    let color = ui.style_color(imgui::StyleColor::TextSelectedBg);
    ui.get_foreground_draw_list()
        .add_rect([left, top], [right, bottom], color)
        .filled(true)
        .build();
    crate::declarative::accessible_values::record_annotation(
        "Recent Search Highlight",
        matched,
        [left, top, right, bottom],
        None,
    );
}

#[cfg(test)]
#[test]
fn match_slices_finds_case_insensitive_recent_query() {
    let home = HomeWorkspace {
        applied: "part2".to_owned(),
        ..Default::default()
    };
    assert_eq!(home.match_slices("Part26.opd"), Some(("", "Part2")));
    assert_eq!(home.match_slices("Assembly1.oad"), None);
}
