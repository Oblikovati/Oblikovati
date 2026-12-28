// SPDX-License-Identifier: GPL-2.0-only
//! The Home workspace: starting points on the left, recent documents on the right.
#[path = "home_search.rs"]
mod home_search;
#[path = "home_layout.rs"]
mod layout;
#[path = "open_options.rs"]
mod open_options;
#[path = "recent_filter.rs"]
pub(crate) mod recent_filter;
#[path = "recent_rows.rs"]
pub(crate) mod recent_rows;
#[path = "recent_view.rs"]
pub(crate) mod recent_view;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use recent_filter::{DateFilter, RecentFilter};
use recent_view::{RecentChecks, RecentColumns, RecentSort, SortField};

/// One recent file with the facts Home shows; example: a row in List View.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiRecentDocument {
    pub path: String,
    pub name: String,
    pub location: String,
    pub kind: crate::GuiTemplateKind,
    pub modified: Option<u64>,
    pub modified_text: String,
    pub modified_age_days: Option<u64>,
    pub opened: u64,
    pub opened_text: String,
    pub size_bytes: Option<u64>,
    pub size_text: String,
    pub pinned: bool,
    /// Named views saved in the file, listed by its open options.
    pub design_views: Vec<String>,
}
/// A recent-list change only the owner of the stored list can make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiRecentAction {
    Remove(String),
    SetPinned { path: String, pinned: bool },
    ClearUnpinned,
}
const SIDE_PANEL_WIDTH: f32 = 240.;
const RECENT_SCROLL_END_PADDING: f32 = 12.;
const NOTICE_TITLE: &str = "Information";
const SORT_POPUP: &str = "##home-sort";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidePanel {
    Filter,
    Columns,
}
/// How the list is shown and narrowed for this session.
#[derive(Default)]
pub(crate) struct HomeWorkspace {
    pub active: bool,
    observed_document: Option<bool>,
    /// The window in front was reached from Home, so closing it returns there.
    pub reached_from_home: bool,
    pub(crate) grid: bool,
    /// What the field holds; the list changes only when Search is activated.
    query: String,
    applied: String,
    history: Vec<String>,
    show_history: bool,
    filter: RecentFilter,
    /// The side panel showing, which stays up while its choices change the list.
    side_panel: Option<SidePanel>,
    /// A file waiting for the once-a-session notice before its properties open.
    noticed_file: Option<String>,
    notice_seen: bool,
    notice_opening: bool,
    sort: RecentSort,
    columns: RecentColumns,
    checks: RecentChecks,
    /// The card under the pointer as of the last frame, which shows its Pin control.
    hovered_card: Option<String>,
    pub hover_changed: bool,
    /// The row whose actions menu is open, which keeps its control when the pointer leaves it.
    menu_row: Option<String>,
    open_options: open_options::FileOpenOptions,
    /// A displayed column being dragged in Column Settings.
    dragged_column: Option<usize>,
    pub requests: HomeRequests,
}
#[derive(Default)]
pub(crate) struct HomeRequests {
    pub new_document: bool,
    pub open_document: bool,
    pub file_properties: Option<String>,
}
impl HomeWorkspace {
    /// Follow entry and exit of the no-document workspace. On launch, `observe_document(None)` opens Home.
    pub(crate) fn observe_document(&mut self, document: Option<u64>) -> bool {
        let has_document = document.is_some();
        let previous = self.observed_document.replace(has_document);
        if previous != Some(has_document) {
            self.active = !has_document;
        }
        previous.is_none() && self.active
    }

    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.open_options.register_dockable(registry)
    }
    pub(crate) fn sync_before_docking(&mut self) {
        if !self.active {
            self.open_options.close();
        }
    }
    fn recent_area(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        let _outline = ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.));
        self.recent_toolbar(ui, icons);
        self.search_history(ui);
        let rows = self.shown_rows(state);
        self.checks.keep_only(&rows);
        self.selected_actions(ui, actions);
        self.draw_recent_body(ui, state.recent_documents.is_empty(), &rows, actions, icons);
        if !rows.is_empty() {
            // Leave breathing room above the document strip when the last row scrolls into view.
            ui.dummy([0., RECENT_SCROLL_END_PADDING]);
        }
    }
    fn draw_recent_body(
        &mut self,
        ui: &Ui,
        all_empty: bool,
        rows: &[&GuiRecentDocument],
        actions: &mut Vec<GuiShellAction>,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        if all_empty {
            if !self.grid {
                self.list(ui, rows, actions, icons);
            }
            return ui.muted_text("No recent documents");
        }
        self.draw_nonempty_recent_body(ui, rows, actions, icons);
    }
    fn draw_nonempty_recent_body(
        &mut self,
        ui: &Ui,
        rows: &[&GuiRecentDocument],
        actions: &mut Vec<GuiShellAction>,
        icons: &crate::icons::GuiRibbonIcons,
    ) {
        if rows.is_empty() {
            return self.no_results(ui);
        }
        if self.grid {
            self.sort_controls(ui);
            self.cards(ui, rows, actions);
        } else {
            self.list(ui, rows, actions, icons);
        }
    }
    fn toggle_panel(&mut self, panel: SidePanel) {
        self.side_panel = (self.side_panel != Some(panel)).then_some(panel);
    }
    fn filter_control(&mut self, ui: &Ui) {
        let count = self.filter.active_count();
        let label = if count == 0 {
            "Filter###home-filter-control".to_owned()
        } else {
            format!("Filter ({count})###home-filter-control")
        };
        if ui.push_button(label) {
            self.toggle_panel(SidePanel::Filter);
        }
        if count > 0 {
            ui.same_line();
            if ui.sign_button("x##clear-filter", "Clear filter", [0.; 2]) {
                self.filter = RecentFilter::default();
            }
        }
    }
    fn filter_rows(&mut self, ui: &Ui) {
        ui.plain_text("Date Modified");
        for choice in DateFilter::ALL {
            if ui.radio_row(choice.label(), self.filter.date == choice) {
                self.filter.date = choice;
            }
        }
        ui.separator();
        ui.plain_text("File Types");
        for (choice, mut chosen) in self.filter.type_rows() {
            if ui.check_row(choice.label(), &mut chosen) {
                self.filter.set_type(choice, chosen);
            }
        }
        ui.separator();
        if ui.push_button("Clear filters") {
            self.filter = RecentFilter::default();
        }
    }
    fn columns_control(&mut self, ui: &Ui) {
        if ui.push_button("Column Settings") {
            self.toggle_panel(SidePanel::Columns);
        }
    }
    fn column_rows(&mut self, ui: &Ui) {
        ui.plain_text("Displayed Columns");
        for (index, column) in self.columns.shown.clone().into_iter().enumerate() {
            self.displayed_column(ui, index, column);
        }
        ui.separator();
        ui.plain_text("Available Columns");
        for column in recent_view::ADJUSTABLE {
            let mut shown = self.columns.shown.contains(&column);
            if ui.check_row(format!("{}##available", column.label()), &mut shown) {
                self.columns.set_shown(column, shown);
            }
        }
        ui.separator();
        if ui.push_button("Reset to default") {
            self.columns = RecentColumns::default();
        }
    }
    /// A row moves to whichever displayed row the pointer is over while it is held.
    fn displayed_column(&mut self, ui: &Ui, index: usize, column: SortField) {
        ui.choice_row(format!("{}##displayed", column.label()));
        if ui.is_item_activated() {
            self.dragged_column = Some(index);
        }
        let over = ui
            .is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM);
        if !ui.is_mouse_down(imgui::MouseButton::Left) {
            self.dragged_column = None;
        }
        if let Some(from) = self.dragged_column.filter(|from| over && *from != index) {
            self.columns.move_to(from, index);
            self.dragged_column = Some(index);
        }
    }
    /// Properties are read from the file: said once a session before the first one opens.
    pub(super) fn request_properties(&mut self, path: &str) {
        if self.notice_seen {
            self.requests.file_properties = Some(path.to_owned());
            return;
        }
        self.noticed_file = Some(path.to_owned());
        self.notice_opening = true;
    }
    fn properties_notice(&mut self, ui: &Ui) {
        if std::mem::take(&mut self.notice_opening) {
            ui.open_popup(NOTICE_TITLE);
        }
        let Some(_notice) = ui.modal_dialog(NOTICE_TITLE) else {
            return;
        };
        ui.plain_text("These properties come from the file on disk.");
        ui.plain_text("Open the document to change its own properties.");
        if crate::widget_abi::button(ui, "OK", [80., 0.]) {
            self.notice_seen = true;
            self.requests.file_properties = self.noticed_file.take();
            ui.close_current_popup();
        }
    }
    fn no_results(&mut self, ui: &Ui) {
        ui.dummy([0., 60.]);
        ui.plain_text("No results");
        ui.muted_text("Try a different search, or remove the filters.");
        if ui.push_button("Clear search and filters") {
            self.query.clear();
            self.applied.clear();
            self.filter = RecentFilter::default();
        }
    }
    fn shown_rows<'a>(&self, state: &'a GuiCommandState) -> Vec<&'a GuiRecentDocument> {
        let mut rows =
            recent_filter::matching_rows(&state.recent_documents, &self.applied, &self.filter);
        self.sort.apply(&mut rows);
        rows
    }
}
const DAY_SECONDS: u64 = 86_400;
impl GuiRecentDocument {
    /// Read a recent file's facts; a missing file keeps its row with blank facts.
    /// Example: `GuiRecentDocument::of_file("/work/Part1.opd", opened, false, SystemTime::now())`.
    pub fn of_file(path: &str, last_opened: u64, pinned: bool, now: std::time::SystemTime) -> Self {
        let file = std::path::Path::new(path);
        let facts = std::fs::metadata(file).ok();
        let modified = facts.as_ref().and_then(|f| f.modified().ok());
        Self {
            path: path.to_owned(),
            name: os_part(file.file_name()),
            location: os_part(file.parent().map(std::path::Path::as_os_str)),
            kind: kind_of_extension(file.extension().and_then(|t| t.to_str())),
            modified: modified.map(unix_seconds),
            modified_text: format_optional_stamp(modified),
            modified_age_days: age_in_days(modified, now),
            opened: last_opened,
            opened_text: format_opened_stamp(last_opened),
            size_bytes: facts.as_ref().map(std::fs::Metadata::len),
            size_text: format_file_size(facts.as_ref()),
            pinned,
            design_views: read_design_view_names(file),
        }
    }
}

const MAX_DESIGN_VIEW_SCAN_BYTES: usize = 512 * 1024;

fn read_design_view_names(file: &std::path::Path) -> Vec<String> {
    let Ok(bytes) = std::fs::read(file) else {
        return Vec::new();
    };
    let slice = bytes
        .get(..bytes.len().min(MAX_DESIGN_VIEW_SCAN_BYTES))
        .unwrap_or(&bytes);
    parse_design_view_names(&String::from_utf8_lossy(slice))
}

fn parse_design_view_names(text: &str) -> Vec<String> {
    let mut views = Vec::new();
    let mut mode = 0u8;
    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if line.len() == trimmed.len() && is_top_level_key(trimmed) {
            mode = enter_view_section(trimmed, &mut views);
        } else {
            collect_view_line(mode, trimmed, &mut views);
        }
    }
    views
}

fn is_top_level_key(trimmed: &str) -> bool {
    !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with("- ")
}

fn enter_view_section(trimmed: &str, views: &mut Vec<String>) -> u8 {
    if let Some(rest) = trimmed.strip_prefix("designViews:") {
        push_inline_yaml_list(rest.trim(), views);
        1
    } else if trimmed.starts_with("partDesignViews:") {
        2
    } else {
        0
    }
}

fn collect_view_line(mode: u8, trimmed: &str, views: &mut Vec<String>) {
    let candidate = match mode {
        1 => trimmed.strip_prefix("- "),
        2 => trimmed
            .strip_prefix("- name:")
            .or_else(|| trimmed.strip_prefix("name:")),
        _ => None,
    };
    if let Some(item) = candidate {
        push_view_name(item, views);
    }
}

fn push_inline_yaml_list(rest: &str, out: &mut Vec<String>) {
    let Some(inner) = rest.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return;
    };
    for part in inner.split(',') {
        push_view_name(part, out);
    }
}

fn push_view_name(raw: &str, out: &mut Vec<String>) {
    let cleaned = raw.trim().trim_matches('"').trim_matches('\'').trim();
    if !cleaned.is_empty()
        && cleaned != "Primary"
        && cleaned != "Last Active"
        && !out.iter().any(|existing| existing == cleaned)
    {
        out.push(cleaned.to_owned());
    }
}
fn format_opened_stamp(last_opened: u64) -> String {
    let opened = std::time::UNIX_EPOCH + std::time::Duration::from_secs(last_opened);
    crate::application::file_system::timestamp_text(opened)
}
fn format_optional_stamp(stamp: Option<std::time::SystemTime>) -> String {
    stamp.map_or_else(String::new, crate::application::file_system::timestamp_text)
}
fn age_in_days(stamp: Option<std::time::SystemTime>, now: std::time::SystemTime) -> Option<u64> {
    stamp
        .and_then(|s| now.duration_since(s).ok())
        .map(|a| a.as_secs() / DAY_SECONDS)
}
fn format_file_size(facts: Option<&std::fs::Metadata>) -> String {
    facts.map_or_else(String::new, |f| format!("{} KB", f.len() / 1024))
}
fn os_part(text: Option<&std::ffi::OsStr>) -> String {
    text.map_or_else(String::new, |t| t.to_string_lossy().into_owned())
}
fn unix_seconds(stamp: std::time::SystemTime) -> u64 {
    stamp
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
fn kind_of_extension(extension: Option<&str>) -> crate::GuiTemplateKind {
    use crate::GuiTemplateKind::{Assembly, Drawing, Part, Presentation};
    match extension {
        Some("oad") => Assembly,
        Some("odd") => Drawing,
        Some("ord") => Presentation,
        _ => Part,
    }
}

#[cfg(test)]
mod dock_tests {
    use super::*;
    #[test]
    fn home_follows_entry_and_exit_of_the_no_document_workspace() {
        let mut home = HomeWorkspace::default();
        assert!(home.observe_document(None));
        assert!(home.active);
        assert!(!home.observe_document(Some(1)));
        assert!(!home.active);
        home.active = true;
        assert!(!home.observe_document(Some(1)));
        assert!(home.active);
        assert!(!home.observe_document(None));
        assert!(home.active);
    }

    #[test]
    fn leaving_home_closes_open_options_before_docking() {
        let mut home = HomeWorkspace::default();
        let mut registry = crate::dockable_lifecycle::DockRegistry::default();
        home.register_dockables(&mut registry).unwrap();
        home.open_options.request(&GuiRecentDocument {
            path: "part.opd".into(),
            name: "part".into(),
            location: "".into(),
            kind: crate::GuiTemplateKind::Part,
            modified: None,
            modified_text: "".into(),
            modified_age_days: None,
            opened: 0,
            opened_text: "".into(),
            size_bytes: None,
            size_text: "".into(),
            pinned: false,
            design_views: Vec::new(),
        });
        registry.reconcile(|_| {}).unwrap();
        home.sync_before_docking();
        let mut closed = Vec::new();
        registry
            .reconcile(|title| closed.push(title.to_string_lossy().into_owned()))
            .unwrap();
        assert_eq!(closed.len(), 1);
    }

    #[test]
    fn parse_design_view_names_reads_legacy_and_part_view_sections() {
        let legacy = "manifest:\n  type: part\ndesignViews:\n- Primary\n- Front\n- \"Section A\"\nother: 1\n";
        assert_eq!(parse_design_view_names(legacy), vec!["Front", "Section A"]);

        let inline = "designViews: [Primary, Front, Iso]\n";
        assert_eq!(parse_design_view_names(inline), vec!["Front", "Iso"]);

        let modern = "partDesignViews:\n  active: 1\n  views:\n    - id: 1\n      name: Primary\n    - id: 2\n      name: Front\nnextSection:\n  name: Ignored\n";
        assert_eq!(parse_design_view_names(modern), vec!["Front"]);
    }
}
