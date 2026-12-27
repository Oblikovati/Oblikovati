// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::dockable_window::DockableWindow;
use crate::{
    GuiParameterAck, GuiParameterDrafts, GuiParameterRow, GuiParameterSnapshot,
    GuiParameterTextEdit, GuiParameterTextField, GuiParameterTextTarget,
};
use imgui::{Condition, Ui};
#[path = "parameter_panel/control_identity.rs"]
mod control_identity;
#[path = "parameter_panel/create.rs"]
mod create;
#[path = "parameter_panel/export_xml.rs"]
mod export_xml;
#[path = "parameter_panel/group.rs"]
mod group;
#[path = "parameter_panel/group_manager.rs"]
mod group_manager;
#[path = "parameter_panel/linked_tables.rs"]
mod linked_tables;
use control_identity::parameter_controls_identity;
pub use group::GuiParameterGroupEdit;
#[path = "parameter_panel/request_state.rs"]
mod request_state;
#[path = "parameter_panel/rows.rs"]
mod rows;
#[path = "parameter_panel/tolerance.rs"]
mod tolerance;
#[path = "parameter_panel/tolerance_format.rs"]
mod tolerance_format;
#[path = "parameter_panel/value_list.rs"]
mod value_list;
pub use create::{GuiParameterCreation, GuiParameterInitialValue};
pub use tolerance::GuiParameterToleranceEdit;
pub use value_list::GuiParameterChoiceEdit;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiParameterLinkEdit {
    pub document: u64,
    pub source_document: u64,
    pub request: u64,
    pub linked: Vec<u64>,
}
impl GuiParameterLinkEdit {
    /// Check the owned source selection before a link command; example: `edit.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        let valid_docs = self.document != 0
            && self.source_document != 0
            && self.document != self.source_document
            && self.request != 0;
        if !valid_docs {
            return Err(format!(
                "GUI link edit {self:?}: expected distinct nonzero document identities and a positive request"
            ));
        }
        let unique: std::collections::BTreeSet<_> = self.linked.iter().collect();
        if unique.len() != self.linked.len() {
            return Err(format!(
                "GUI link edit {:?}: expected unique source parameter identities",
                self.linked
            ));
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiParameterToggleField {
    Boolean,
    Key,
    Export,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiParameterRowOperation {
    CopyToUser,
    Delete,
    EditValueList,
    EditTolerance,
    AddToGroup,
    RemoveFromGroups,
    ClearValueList,
}
#[derive(Clone, Debug, PartialEq)]
pub enum GuiParameterAction {
    GroupManagement(GuiParameterGroupAction),
    Link(GuiParameterLinkEdit),
    DeleteLinkedTable {
        document: u64,
        table: i64,
    },
    Add(GuiParameterCreation),
    Row {
        document: u64,
        parameter: u64,
        operation: GuiParameterRowOperation,
    },
    Text(GuiParameterTextEdit),
    Choices(GuiParameterChoiceEdit),
    Tolerance(GuiParameterToleranceEdit),
    Group(GuiParameterGroupEdit),
    Toggle {
        document: u64,
        parameter: u64,
        field: GuiParameterToggleField,
        value: bool,
    },
    ExportXml {
        document: u64,
        filename: String,
        key_only: bool,
    },
}
/// A document-level change to immutable-keyed parameter groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiParameterGroupAction {
    Create {
        document: u64,
        internal_name: String,
        display_name: String,
        client_id: String,
    },
    Rename {
        document: u64,
        internal_name: String,
        display_name: String,
    },
    Delete {
        document: u64,
        internal_name: String,
        delete_parameters: bool,
    },
    RemoveMember {
        document: u64,
        internal_name: String,
        parameter: u64,
    },
}
type GroupActionParts<'a> = (u64, &'a str, Option<&'a str>, Option<&'a str>);

impl GuiParameterGroupAction {
    /// Reject malformed names before they reach the document owner; example: `action.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        let (document, key, display, client) = self.validation_parts()?;
        let bad = document == 0
            || key.is_empty()
            || key.contains('\0')
            || display.is_some_and(|v| v.is_empty() || v.contains('\0'))
            || client.is_some_and(|v| v.contains('\0'));
        if bad {
            return Err(format!(
                "GUI parameter group action {self:?}: expected a nonzero document, nonempty NUL-free key and valid presentation text"
            ));
        }
        Ok(())
    }
    fn validation_parts(&self) -> Result<GroupActionParts<'_>, String> {
        if matches!(self, Self::RemoveMember { parameter: 0, .. }) {
            return Err(format!(
                "GUI parameter group action {self:?}: expected a nonzero member identity"
            ));
        }
        let (display, client) = match self {
            Self::Create {
                display_name: n,
                client_id: c,
                ..
            } => (Some(n.as_str()), Some(c.as_str())),
            Self::Rename {
                display_name: n, ..
            } => (Some(n.as_str()), None),
            Self::Delete { .. } | Self::RemoveMember { .. } => (None, None),
        };
        Ok((self.document(), self.internal_name(), display, client))
    }
    fn internal_name(&self) -> &str {
        match self {
            Self::Create { internal_name, .. }
            | Self::Rename { internal_name, .. }
            | Self::Delete { internal_name, .. }
            | Self::RemoveMember { internal_name, .. } => internal_name,
        }
    }
    /// Returns the target document identifier for this parameter group action.
    pub fn document(&self) -> u64 {
        match self {
            Self::Create { document, .. }
            | Self::Rename { document, .. }
            | Self::Delete { document, .. }
            | Self::RemoveMember { document, .. } => *document,
        }
    }
}
pub(crate) struct ParameterPanel {
    open: crate::dockable_lifecycle::DockableState,
    snapshot: Option<GuiParameterSnapshot>,
    search: String,
    drafts: GuiParameterDrafts,
    issue: Option<String>,
    metadata_issue: Option<String>,
    creation: create::ParameterCreationForm,
    value_list: value_list::ParameterValueListEditor,
    tolerance: tolerance::ParameterToleranceEditor,
    group: group::ParameterGroupEditor,
    group_manager: group_manager::ParameterGroupManager,
    link_picker: linked_tables::LinkPicker,
    export_xml: export_xml::ParameterExportXml,
    pan_status_active: bool,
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
        self.link_picker.register_dockable(registry)
    }
    pub(crate) fn new() -> Result<Self, String> {
        Ok(Self {
            open: Default::default(),
            snapshot: None,
            search: String::new(),
            drafts: GuiParameterDrafts::new(1024 * 1024, 4096)?,
            issue: None,
            metadata_issue: None,
            creation: Default::default(),
            value_list: Default::default(),
            tolerance: Default::default(),
            group: Default::default(),
            group_manager: Default::default(),
            link_picker: Default::default(),
            export_xml: Default::default(),
            pan_status_active: false,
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
            GuiParameterAction::Add(c) => _ = self.creation.acknowledge(c, res),
            GuiParameterAction::Link(e) => self.link_picker.acknowledge(e, res),
            GuiParameterAction::Text(e) => _ = self.acknowledge(e, res),
            GuiParameterAction::GroupManagement(e) => {
                if let Some(issue) = self.group_manager.acknowledge(e, res) {
                    self.issue = Some(issue);
                }
            }
            _ => self.issue = res.err(),
        }
    }
    pub(crate) fn draw(&mut self, ui: &Ui) -> Vec<GuiParameterAction> {
        let mut actions = Vec::new();
        if !self.open.is_open() {
            self.tolerance.draw(ui, &mut actions);
            return actions;
        }
        self.draw_main_window(ui, &mut actions);
        self.consume_editor_actions(&mut actions);
        self.value_list.draw(ui, &mut actions);
        self.tolerance.draw(ui, &mut actions);
        self.group.draw(ui, &mut actions);
        self.link_picker
            .draw(ui, self.snapshot.as_ref(), &mut actions);
        actions
    }
    fn draw_main_window(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        let mut open = self.open.is_open();
        crate::widget_abi::window_size(ui, [1020., 560.], Condition::FirstUseEver);
        Self::dockable_window(ui, "Parameters", &mut open).build(|| self.draw_body(ui, actions));
        if ui.is_key_pressed_no_repeat(imgui::Key::F2) {
            self.pan_status_active = true;
        }
        if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            open = false;
        }
        if !open {
            self.open.set_open(false);
            self.pan_status_active = false;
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
            GuiParameterRowOperation::AddToGroup => {
                self.group.open(document, row);
                Ok(())
            }
            GuiParameterRowOperation::EditValueList => self.value_list.open(document, row),
            GuiParameterRowOperation::EditTolerance => self.tolerance.open(document, row),
            found => Err(format!(
                "GUI row editor operation {found:?}: expected a value-list, tolerance, or group editor"
            )),
        }
    }
    fn draw_body(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        self.draw_search_bar(ui);
        if let Some(issue) = &self.metadata_issue {
            ui.plain_text("Parameter view unavailable:");
            return ui.plain_text_wrapped(issue.replace('\0', "\\0"));
        }
        let Some((doc, name)) = self
            .snapshot
            .as_ref()
            .map(|s| (s.document, s.document_name.clone()))
        else {
            return ui.plain_text("Open a part or assembly to edit parameters.");
        };
        self.draw_body_toolbar(ui, doc, &name, actions);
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
    fn draw_search_bar(&mut self, ui: &Ui) {
        ui.set_next_item_width(-1.);
        ui.input_text("##parameter-search", &mut self.search)
            .build();
        ui.tell_field("Search parameters", &self.search);
    }
    fn draw_body_toolbar(
        &mut self,
        ui: &Ui,
        document: u64,
        document_name: &str,
        actions: &mut Vec<GuiParameterAction>,
    ) {
        if crate::widget_abi::button(ui, "Export to XML...", [0.; 2]) {
            self.export_xml
                .request(document, format!("{document_name}-params.xml"));
        }
        self.export_xml.draw(ui, actions);
        ui.same_line();
        if crate::widget_abi::button(ui, "Done", [0.; 2]) {
            self.open.set_open(false);
        }
    }
    fn draw_parameter_sections(&mut self, ui: &Ui, actions: &mut Vec<GuiParameterAction>) {
        let Some(snap) = &self.snapshot else {
            return;
        };
        let filter = self.search.trim().to_lowercase();
        let has_ref = snap
            .rows
            .iter()
            .any(|r| r.detail.parameter_info.kind == "reference");
        for (title, kind, show) in parameter_sections(has_ref) {
            if show {
                let d = &mut self.drafts;
                export_xml::draw_parameter_section(ui, (title, kind), snap, &filter, d, actions);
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
            | GuiParameterRowOperation::AddToGroup
    )
}
#[cfg(test)]
fn parameter_matches(row: &GuiParameterRow, user: bool, filter: &str) -> bool {
    let information = &row.detail.parameter_info;
    if (information.kind == "user") != user {
        return false;
    }
    [
        &information.name,
        &information.expression,
        &row.detail.comment,
    ]
    .iter()
    .any(|text| text.to_lowercase().contains(filter))
}
#[cfg(test)]
#[path = "parameter_panel/tests.rs"]
mod tests;
