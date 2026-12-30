// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{
    GuiParameterAck, GuiParameterDrafts, GuiParameterRow, GuiParameterSnapshot,
    GuiParameterTextEdit, GuiParameterTextField, GuiParameterTextTarget,
};
use imgui::{Condition, Ui};
#[path = "parameter_panel/actions.rs"]
mod actions;
#[path = "parameter_panel/control_identity.rs"]
mod control_identity;
#[path = "parameter_panel/create.rs"]
mod create;
#[path = "parameter_panel/escape.rs"]
mod escape;
#[path = "parameter_panel/export_xml.rs"]
mod export_xml;
#[path = "parameter_panel/group.rs"]
mod group;
#[path = "parameter_panel/group_manager.rs"]
mod group_manager;
#[path = "parameter_panel/import_xml.rs"]
mod import_xml;
#[path = "parameter_panel/linked_tables.rs"]
mod linked_tables;
#[path = "parameter_panel/property_format.rs"]
mod property_format;
#[path = "parameter_panel/purge_unused.rs"]
mod purge_unused;
#[path = "parameter_panel/row_filter.rs"]
mod row_filter;
pub use actions::{
    GuiParameterAction, GuiParameterGroupAction, GuiParameterLinkEdit, GuiParameterRowOperation,
    GuiParameterToggleField, GuiParameterValueType, GuiParameterWindowTool,
};
use control_identity::parameter_controls_identity;
pub use group::GuiParameterGroupEdit;
#[path = "parameter_panel/request_state.rs"]
mod request_state;
#[path = "parameter_panel/rows.rs"]
mod rows;
#[path = "parameter_panel/table_height.rs"]
mod table_height;
#[path = "parameter_panel/tolerance.rs"]
mod tolerance;
#[path = "parameter_panel/tolerance_format.rs"]
mod tolerance_format;
#[path = "parameter_panel/tool_bar.rs"]
mod tool_bar;
#[path = "parameter_panel/value_list.rs"]
mod value_list;
#[path = "parameter_panel/value_type_menu.rs"]
mod value_type_menu;
pub use create::{GuiParameterCreation, GuiParameterInitialValue};
pub use property_format::GuiParameterPropertyFormatEdit;
pub use tolerance::GuiParameterToleranceEdit;
pub use value_list::GuiParameterChoiceEdit;
pub(crate) struct ParameterPanel {
    open: crate::dockable_lifecycle::DockableState,
    snapshot: Option<GuiParameterSnapshot>,
    search: row_filter::RowSearch,
    drafts: GuiParameterDrafts,
    issue: Option<String>,
    metadata_issue: Option<String>,
    creation: create::ParameterCreationForm,
    value_list: value_list::ParameterValueListEditor,
    tolerance: tolerance::ParameterToleranceEditor,
    group: group::ParameterGroupEditor,
    group_manager: group_manager::ParameterGroupManager,
    link_picker: linked_tables::LinkPicker,
    tools: tool_bar::ParameterTools,
    property_format: property_format::ParameterPropertyFormatEditor,
    pan_status_active: bool,
    keyboard: escape::KeyboardUse,
}
impl DockableWindow for ParameterPanel {}
impl ParameterPanel {
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Parameters", &self.open)?;
        self.group.register_dockable(registry)?;
        self.tolerance.register_dockable(registry)?;
        self.value_list.register_dockable(registry)?;
        self.property_format.register_dockable(registry)?;
        self.link_picker.register_dockable(registry)
    }
    pub(crate) fn new() -> Result<Self, String> {
        Ok(Self {
            open: Default::default(),
            snapshot: None,
            search: Default::default(),
            drafts: GuiParameterDrafts::new(1024 * 1024, 4096)?,
            issue: None,
            metadata_issue: None,
            creation: Default::default(),
            value_list: Default::default(),
            tolerance: Default::default(),
            group: Default::default(),
            group_manager: Default::default(),
            link_picker: Default::default(),
            tools: Default::default(),
            property_format: Default::default(),
            pan_status_active: false,
            keyboard: Default::default(),
        })
    }
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        (self.open.is_open() && self.pan_status_active).then_some("Pan the current view")
    }
    pub(crate) fn replace_snapshot(
        &mut self,
        snapshot: Option<GuiParameterSnapshot>,
    ) -> Result<bool, String> {
        self.drafts.synchronize(snapshot.as_ref())?;
        self.creation
            .synchronize(snapshot.as_ref().map(|view| view.document));
        self.value_list.synchronize(snapshot.as_ref());
        self.property_format.synchronize(snapshot.as_ref());
        self.tolerance.synchronize(snapshot.as_ref());
        self.group.synchronize(snapshot.as_ref());
        self.group_manager.synchronize(snapshot.as_ref());
        self.link_picker.synchronize(snapshot.as_ref());
        let changed = self.snapshot != snapshot || self.metadata_issue.is_some();
        self.metadata_issue = None;
        self.snapshot = snapshot;
        Ok(changed)
    }
    pub(crate) fn report_metadata_issue(&mut self, issue: String) -> Result<bool, String> {
        let changed = self.snapshot.is_some() || self.metadata_issue.as_ref() != Some(&issue);
        self.replace_snapshot(None)?;
        self.metadata_issue = Some(issue);
        Ok(changed)
    }
    pub(crate) fn set_open(&mut self, open: bool) {
        self.open.set_open(open);
    }
    pub(crate) fn is_open(&self) -> bool {
        self.open.is_open()
    }
    pub(crate) fn needs_snapshot(&self) -> bool {
        self.is_open() || self.tolerance.is_open()
    }
    pub(crate) fn acknowledge(
        &mut self,
        edit: &GuiParameterTextEdit,
        result: Result<(), String>,
    ) -> GuiParameterAck {
        self.drafts.acknowledge(edit, result)
    }
    pub(crate) fn acknowledge_action(
        &mut self,
        action: &GuiParameterAction,
        res: Result<(), String>,
    ) {
        match action {
            GuiParameterAction::Group(e) => _ = self.group.acknowledge(e, res),
            GuiParameterAction::Tolerance(e) => _ = self.tolerance.acknowledge(e, res),
            GuiParameterAction::Choices(e) => _ = self.value_list.acknowledge(e, res),
            GuiParameterAction::PropertyFormat(e) => _ = self.property_format.acknowledge(e, res),
            GuiParameterAction::Add(c) => _ = self.creation.acknowledge(c, res),
            GuiParameterAction::Link(e) => self.link_picker.acknowledge(e, res),
            GuiParameterAction::Text(e) => _ = self.acknowledge(e, res),
            GuiParameterAction::GroupManagement(e) => {
                let issue = self.group_manager.acknowledge(e, res);
                self.issue = issue.or(self.issue.take());
            }
            _ => self.issue = res.err(),
        }
    }
    pub(crate) fn draw(&mut self, ui: &Ui) -> Vec<GuiParameterAction> {
        let mut actions = Vec::new();
        if !self.open.is_open() {
            self.pan_status_active = false;
            self.tolerance.draw(ui, &mut actions);
            return actions;
        }
        let is_used_inside = escape::is_used_inside(ui);
        self.draw_main_window(ui, &mut actions);
        self.close_on_escape(ui, is_used_inside);
        self.keyboard.is_busy_inside = escape::is_used_inside(ui);
        self.consume_editor_actions(&mut actions);
        self.value_list.draw(ui, &mut actions);
        self.property_format.draw(ui, &mut actions);
        self.tolerance.draw(ui, &mut actions);
        self.group.draw(ui, &mut actions);
        self.link_picker
            .draw(ui, self.snapshot.as_ref(), &mut actions);
        actions
    }
    fn draw_main_window(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        let mut open = self.open.is_open();
        crate::widget_abi::window_size(ui, [1020., 560.], Condition::FirstUseEver);
        let family = imgui::WindowFocusedFlags::ROOT_AND_CHILD_WINDOWS;
        let focus = Self::dockable_window(ui, "Parameters", &mut open).build(|| {
            self.draw_body(ui, actions);
            ui.is_window_focused_with_flags(family)
        });
        self.keyboard.has_focus = focus.unwrap_or(false);
        if ui.is_key_pressed_no_repeat(imgui::Key::F2) {
            // The key is for the view, thus a cell does not keep the keyboard.
            crate::widget_abi::end_text_edit(ui);
            self.pan_status_active = true;
        }
        if !open {
            self.open.set_open(false);
        }
    }
    fn consume_editor_actions(&mut self, actions: &mut Vec<GuiParameterAction>) {
        actions.retain(|action| {
            let GuiParameterAction::Row {
                document,
                parameter,
                operation,
            } = action
            else {
                return true;
            };
            if !is_row_editor_operation(*operation) {
                return true;
            }
            self.issue = self
                .open_row_editor(*document, *parameter, *operation)
                .err();
            false
        });
    }
    pub(crate) fn close_tolerance_inspection(&mut self) {
        self.tolerance.close_inspection();
    }

    pub(crate) fn open_row_editor(
        &mut self,
        document: u64,
        parameter: u64,
        operation: GuiParameterRowOperation,
    ) -> Result<(), String> {
        let row = find_parameter_row(self.snapshot.as_ref(), document, parameter)?;
        match operation {
            GuiParameterRowOperation::AddToGroup => self.group.open(document, row),
            GuiParameterRowOperation::EditValueList => self.value_list.open(document, row),
            GuiParameterRowOperation::EditTolerance => self.tolerance.open(document, row),
            GuiParameterRowOperation::EditPropertyFormat => {
                self.property_format.open(document, row)
            }
            found => Err(format!(
                "GUI row editor operation {found:?}: expected a value-list, tolerance, or group editor"
            )),
        }
    }
    fn draw_body(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        self.search.draw(ui);
        if let Some(issue) = &self.metadata_issue {
            ui.plain_text("Parameter view unavailable:");
            return ui.plain_text_wrapped(issue.replace('\0', "\\0"));
        }
        let Some(view) = &self.snapshot else {
            return ui.plain_text("Open a part or assembly to edit parameters.");
        };
        if self.tools.draw(ui, view, actions) {
            self.open.set_open(false);
        }
        self.draw_parameter_sections(ui, actions);
        self.draw_body_footer(ui, actions);
    }
    fn draw_body_footer(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        if let Some(snapshot) = &self.snapshot {
            self.creation.draw(ui, actions);
            linked_tables::draw_linked_tables(ui, snapshot, actions, &mut self.link_picker);
            self.group_manager.draw(ui, snapshot, actions);
        }
        if let Some(issue) = &self.issue {
            ui.plain_text_wrapped(issue.replace('\0', "\\0"));
        }
    }
    fn draw_parameter_sections(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        let Some(snap) = &self.snapshot else {
            return;
        };
        let has_ref = snap
            .rows
            .iter()
            .any(|r| r.detail.parameter_info.kind == "reference");
        for (title, kind, show) in parameter_sections(has_ref) {
            if show {
                let d = &mut self.drafts;
                let search = &self.search;
                export_xml::draw_parameter_section(ui, (title, kind), snap, search, d, actions);
            }
        }
    }
}
fn parameter_sections(has_ref: bool) -> [(&'static str, &'static str, bool); 3] {
    [
        ("Model Parameters", "model", true),
        ("Reference Parameters", "reference", has_ref),
        ("User Parameters", "user", true),
    ]
}
fn find_parameter_row(
    snapshot: Option<&GuiParameterSnapshot>,
    document: u64,
    parameter: u64,
) -> Result<&GuiParameterRow, String> {
    snapshot
        .filter(|view| view.document == document)
        .and_then(|view| view.rows.iter().find(|row| row.parameter == parameter))
        .ok_or_else(|| {
            format!(
                "GUI row editor target {document}/{parameter}: expected a current parameter row"
            )
        })
}
fn is_row_editor_operation(op: GuiParameterRowOperation) -> bool {
    matches!(
        op,
        GuiParameterRowOperation::EditValueList
            | GuiParameterRowOperation::EditTolerance
            | GuiParameterRowOperation::EditPropertyFormat
            | GuiParameterRowOperation::AddToGroup
    )
}
#[cfg(test)]
#[path = "parameter_panel/tests.rs"]
mod tests;
