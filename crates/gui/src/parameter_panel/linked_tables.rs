// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::accessible_controls::AccessibleControls;
use imgui::TableFlags;
use oblikovati_api::wire::DerivedParameterTableInfo;
#[derive(Default)]
pub(super) struct LinkPicker {
    open: crate::dockable_lifecycle::DockableState,
    source: Option<u64>,
    checked: std::collections::BTreeSet<u64>,
    /// The sources before Browse; the next new source is the selected file.
    before_browse: Option<std::collections::BTreeSet<u64>>,
    request: request_state::ParameterEditRequest<GuiParameterLinkEdit>,
}
impl DockableWindow for LinkPicker {}
impl LinkPicker {
    pub(super) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Link Parameters", &self.open)
    }
    pub(super) fn synchronize(&mut self, snapshot: Option<&GuiParameterSnapshot>) {
        self.select_browsed(snapshot);
        let valid = snapshot.is_some_and(|view| {
            self.source
                .is_none_or(|id| view.link_sources.iter().any(|source| source.document == id))
        });
        if !valid {
            self.close();
        }
    }
    fn select_browsed(&mut self, snapshot: Option<&GuiParameterSnapshot>) {
        let (Some(known), Some(view)) = (&self.before_browse, snapshot) else {
            return;
        };
        let mut sources = view.link_sources.iter().map(|source| source.document);
        if let Some(new) = sources.find(|id| !known.contains(id)) {
            self.source = Some(new);
            self.checked.clear();
            self.before_browse = None;
        }
    }
    fn browse(&mut self, view: &GuiParameterSnapshot, actions: &mut Vec<GuiParameterAction>) {
        let sources = view.link_sources.iter().map(|source| source.document);
        self.before_browse = Some(sources.collect());
        let document = view.document;
        let tool = GuiParameterWindowTool::BrowseLinkSource;
        actions.push(GuiParameterAction::Window { document, tool });
    }
    pub(super) fn open(&mut self) {
        self.open.set_open(true);
        self.source = None;
        self.checked.clear();
        self.request.retire();
    }
    pub(super) fn close(&mut self) {
        self.open.set_open(false);
        self.before_browse = None;
        self.source = None;
        self.checked.clear();
        self.request.retire();
    }
    pub(super) fn is_shown(&self) -> bool {
        self.open.is_open()
    }
    pub(super) fn acknowledge(&mut self, edit: &GuiParameterLinkEdit, result: Result<(), String>) {
        if self.request.acknowledge(edit, result) == GuiParameterAck::Applied {
            self.close();
        }
    }
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        snapshot: Option<&GuiParameterSnapshot>,
        actions: &mut Vec<GuiParameterAction>,
    ) {
        if !self.open.is_open() {
            return;
        }
        let Some(snapshot) = snapshot else {
            return self.close();
        };
        let mut open = true;
        crate::widget_abi::window_size(ui, [360., 320.], Condition::FirstUseEver);
        Self::dockable_window(ui, "Link Parameters", &mut open)
            .build(|| self.draw_body(ui, snapshot, actions));
        if !open {
            self.close();
        }
    }
    fn draw_body(
        &mut self,
        ui: &Ui,
        snapshot: &GuiParameterSnapshot,
        actions: &mut Vec<GuiParameterAction>,
    ) {
        let _identity = parameter_controls_identity(ui, Some(snapshot.document), self.source);
        if snapshot.link_sources.is_empty() {
            ui.plain_text("No other open document offers parameters to link.");
        } else {
            self.draw_sources(ui, snapshot);
            self.draw_parameters(ui, snapshot);
        }
        if crate::widget_abi::button(ui, "Browse...", [0.; 2]) {
            self.browse(snapshot, actions);
        }
        ui.separator();
        self.draw_body_actions(ui, snapshot, actions);
    }
    fn draw_body_actions(
        &mut self,
        ui: &Ui,
        snapshot: &GuiParameterSnapshot,
        actions: &mut Vec<GuiParameterAction>,
    ) {
        let _disabled = ui.begin_disabled(self.request.pending.is_some() || self.source.is_none());
        if crate::widget_abi::button(ui, "Link", [0.; 2]) {
            self.enqueue(snapshot, actions);
        }
        drop(_disabled);
        ui.same_line();
        if crate::widget_abi::button(ui, "Cancel", [0.; 2]) {
            self.close();
        }
        if let Some(issue) = &self.request.issue {
            ui.plain_text_wrapped(issue.replace('\0', "\\0"));
        }
    }
    fn draw_sources(&mut self, ui: &Ui, snapshot: &GuiParameterSnapshot) {
        ui.plain_text("Derive parameters from:");
        let preview = self
            .selected_source(snapshot)
            .map_or("(choose a document)", |s| s.display_name.as_str());
        let Some(_combo) = ui
            .drop_list("##link-source", preview)
            .name("Derive parameters from")
            .open()
        else {
            return;
        };
        self.draw_source_choices(ui, snapshot);
    }
    fn draw_source_choices(&mut self, ui: &Ui, snapshot: &GuiParameterSnapshot) {
        for source in &snapshot.link_sources {
            let selected = self.source == Some(source.document);
            if crate::widget_abi::selectable(ui, &source.display_name, selected, false) && !selected
            {
                self.source = Some(source.document);
                self.checked.clear();
            }
        }
    }
    fn selected_source<'a>(
        &self,
        snapshot: &'a GuiParameterSnapshot,
    ) -> Option<&'a crate::GuiParameterLinkSource> {
        self.source
            .and_then(|id| snapshot.link_sources.iter().find(|s| s.document == id))
    }
    fn draw_parameters(&mut self, ui: &Ui, snapshot: &GuiParameterSnapshot) {
        let Some(source) = self.selected_source(snapshot) else {
            return;
        };
        ui.separator();
        ui.plain_text("Parameters");
        for parameter in &source.parameters {
            let mut checked = self.checked.contains(&parameter.parameter);
            if ui.check_row(&parameter.name, &mut checked) {
                if checked {
                    self.checked.insert(parameter.parameter);
                } else {
                    self.checked.remove(&parameter.parameter);
                }
            }
        }
    }
    fn enqueue(&mut self, snapshot: &GuiParameterSnapshot, actions: &mut Vec<GuiParameterAction>) {
        let Some(source_document) = self.source else {
            return;
        };
        let request = match self.request.prepare() {
            Ok(request) => request,
            Err(issue) => return self.request.issue = Some(issue),
        };
        let edit = GuiParameterLinkEdit {
            document: snapshot.document,
            source_document,
            request,
            linked: self.checked.iter().copied().collect(),
        };
        match self.request.publish(request, edit.clone()) {
            Ok(()) => actions.push(GuiParameterAction::Link(edit)),
            Err(issue) => self.request.issue = Some(issue),
        }
    }
}
pub(super) fn draw_linked_tables(
    ui: &Ui,
    snapshot: &GuiParameterSnapshot,
    actions: &mut Vec<GuiParameterAction>,
    picker: &mut LinkPicker,
) {
    let _identity = parameter_controls_identity(ui, Some(snapshot.document), None);
    ui.separator();
    ui.plain_text("Linked Parameters");
    if snapshot.linked_tables.is_empty() {
        ui.plain_text("(none linked)");
    } else {
        draw_linked_tables_grid(ui, snapshot, actions);
    }
    if crate::widget_abi::button(ui, "Link...", [0.; 2]) {
        picker.open();
    }
}
fn draw_linked_tables_grid(
    ui: &Ui,
    snapshot: &GuiParameterSnapshot,
    actions: &mut Vec<GuiParameterAction>,
) {
    let rows = snapshot.linked_tables.len().min(8) + 1;
    let size = [0., ui.frame_height_with_spacing() * rows as f32];
    let flags = TableFlags::BORDERS | TableFlags::ROW_BG | TableFlags::SCROLL_Y;
    let Some(_table) =
        crate::widget_abi::begin_table_with_sizing(ui, "##linked-tables", 4, flags, size, 0.)
    else {
        return;
    };
    draw_linked_tables_body(ui, snapshot, actions);
}
fn draw_linked_tables_body(
    ui: &Ui,
    snapshot: &GuiParameterSnapshot,
    actions: &mut Vec<GuiParameterAction>,
) {
    for label in ["Source", "Linked", "Health", ""] {
        ui.table_setup_column(label);
    }
    ui.table_setup_scroll_freeze(0, 1);
    ui.table_headers_row();
    for table in &snapshot.linked_tables {
        draw_linked_table_row(ui, snapshot.document, table, actions);
    }
}
fn draw_linked_table_row(
    ui: &Ui,
    document: u64,
    table: &DerivedParameterTableInfo,
    actions: &mut Vec<GuiParameterAction>,
) {
    let _identity = ui.push_id(format!("linked-table:{}", table.id));
    draw_linked_table_cells(ui, table);
    ui.table_next_column();
    if crate::widget_abi::button(ui, "Delete", [0.; 2]) {
        let action = GuiParameterAction::DeleteLinkedTable {
            document,
            table: table.id,
        };
        actions.push(action);
    }
}
fn draw_linked_table_cells(ui: &Ui, table: &DerivedParameterTableInfo) {
    let linked = table.linked.as_deref().unwrap_or_default().join(", ");
    let health = linked_health_label(&table.health);
    ui.table_next_row();
    for text in [table.source_document.as_str(), &linked, health] {
        ui.table_next_column();
        ui.plain_text(text);
    }
}
fn linked_health_label(health: &str) -> &str {
    if health.is_empty() {
        return "OK";
    }
    health
}
#[cfg(test)]
#[path = "linked_tables/tests.rs"]
mod tests;
