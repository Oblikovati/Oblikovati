// SPDX-License-Identifier: GPL-2.0-only
//! The requests of the Parameters window to the owner of the document.

use super::{
    GuiParameterChoiceEdit, GuiParameterCreation, GuiParameterGroupEdit,
    GuiParameterPropertyFormatEdit, GuiParameterTextEdit, GuiParameterToleranceEdit,
};
use oblikovati_api::types::ModelValueType;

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
/// The type of the value that a user parameter gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiParameterValueType {
    Numeric(oblikovati_foundation::Dimension),
    Text,
    Boolean,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiParameterRowOperation {
    CopyToUser,
    Delete,
    EditValueList,
    EditTolerance,
    EditPropertyFormat,
    AddToGroup,
    RemoveFromGroups,
    ClearValueList,
    /// A different unit type, or a text or a true or false value, for a user parameter.
    ChangeType(GuiParameterValueType),
}
/// The tools of the window that change no parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiParameterWindowTool {
    /// Select the file of a document that gives its parameters.
    BrowseLinkSource,
    /// Select if each change goes into the model at once.
    ImmediateUpdate(bool),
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
    /// Add and change the parameters that an XML file has.
    ImportXml {
        document: u64,
        filename: String,
    },
    /// Delete the user parameters that nothing reads and that the user marked.
    PurgeUnused {
        document: u64,
        parameters: Vec<u64>,
    },
    /// The model uses this size of each parameter with a tolerance.
    SetAllValues {
        document: u64,
        selection: ModelValueType,
    },
    PropertyFormat(GuiParameterPropertyFormatEdit),
    Window {
        document: u64,
        tool: GuiParameterWindowTool,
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
