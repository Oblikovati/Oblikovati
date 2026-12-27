// SPDX-License-Identifier: GPL-2.0-only
//! Edits of the Parameters editor. Each edit is one undo step, and the editor gets the result.

use super::unavailable;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::USER_PARAM,
    wire::{
        DerivedParameterTableAddArgs, DerivedParameterTableDeleteArgs,
        METHOD_PARAMETERS_DERIVED_TABLES_ADD, METHOD_PARAMETERS_DERIVED_TABLES_DELETE,
    },
};
use oblikovati_gui::{
    GuiParameterAction, GuiParameterCreation, GuiParameterGroupAction, GuiParameterInitialValue,
    GuiParameterLinkEdit, GuiParameterRowOperation, GuiParameterTextEdit, GuiParameterTextField,
    GuiParameterToggleField,
};
use oblikovati_workspace::{DocumentFiles, ParameterLinkSource, ParameterSheet};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn handle_parameter_action(&mut self, action: &GuiParameterAction) {
        let done = self.run_parameter_action(action);
        if let Err(issue) = &done {
            self.status_message.clone_from(issue);
        }
        self.shell.acknowledge_parameter_action(action, done);
    }

    fn run_parameter_action(&mut self, action: &GuiParameterAction) -> Result<(), String> {
        self.require_active(action_document(action))?;
        if let GuiParameterAction::ExportXml {
            filename, key_only, ..
        } = action
        {
            return self.export_parameters(filename, *key_only);
        }
        if let GuiParameterAction::DeleteLinkedTable { table, .. } = action {
            let args = DerivedParameterTableDeleteArgs { id: *table };
            return self.run_wire_change(METHOD_PARAMETERS_DERIVED_TABLES_DELETE, &args);
        }
        if let GuiParameterAction::Link(edit) = action {
            return self.link_parameters(edit);
        }
        let label = action_label(action);
        self.workspace
            .edit_parameters(label, |sheet, last_id| apply(sheet, last_id, action))?;
        self.sync_display_from_workspace().map(|_| ())
    }

    /// The picker has identities of the source; a table stores the names.
    fn link_parameters(&mut self, edit: &GuiParameterLinkEdit) -> Result<(), String> {
        edit.validate()?;
        let sources = self.workspace.parameter_link_sources();
        let source = sources
            .into_iter()
            .find(|source| source.document == edit.source_document);
        let source = source.ok_or_else(|| {
            format!(
                "link parameters of document {}: expected an open document with user parameters",
                edit.source_document
            )
        })?;
        let args = DerivedParameterTableAddArgs {
            linked: Some(linked_names(&source, &edit.linked)?),
            source_document: source.reference,
        };
        self.run_wire_change(METHOD_PARAMETERS_DERIVED_TABLES_ADD, &args)
    }

    /// Write the parameters as XML. A relative name is in the folder of the document.
    fn export_parameters(&self, filename: &str, key_only: bool) -> Result<(), String> {
        let document = self.workspace.active_document();
        let Some(sheet) = document.and_then(|document| document.parameters()) else {
            return Err("parameter export: expected a document that owns parameters".into());
        };
        let folder = document
            .and_then(|document| document.path())
            .and_then(|path| path.parent());
        let target = folder.map_or_else(|| filename.into(), |folder| folder.join(filename));
        std::fs::write(&target, parameters_xml(sheet, key_only)?)
            .map_err(|cause| format!("export parameters to {target:?}: {cause}"))
    }
}

fn linked_names(source: &ParameterLinkSource, linked: &[u64]) -> Result<Vec<String>, String> {
    let name = |id: &u64| {
        let found = source.parameters.iter().find(|(known, _)| known == id);
        found.map(|(_, name)| name.clone()).ok_or_else(|| {
            format!(
                "linked parameter {id}: expected a numeric user parameter of {}",
                source.display_name
            )
        })
    };
    linked.iter().map(name).collect()
}

fn action_document(action: &GuiParameterAction) -> u64 {
    match action {
        GuiParameterAction::GroupManagement(edit) => edit.document(),
        GuiParameterAction::Link(edit) => edit.document,
        GuiParameterAction::Add(creation) => creation.document,
        GuiParameterAction::Text(edit) => edit.target.document,
        GuiParameterAction::Choices(edit) => edit.target.document,
        GuiParameterAction::Tolerance(edit) => edit.target.document,
        GuiParameterAction::Group(edit) => edit.target.document,
        GuiParameterAction::DeleteLinkedTable { document, .. }
        | GuiParameterAction::Row { document, .. }
        | GuiParameterAction::Toggle { document, .. }
        | GuiParameterAction::ExportXml { document, .. } => *document,
    }
}

fn action_label(action: &GuiParameterAction) -> &'static str {
    match action {
        GuiParameterAction::Add(_) => "Add Parameter",
        GuiParameterAction::GroupManagement(_) => "Edit Parameter Group",
        GuiParameterAction::Row { operation, .. } => match operation {
            GuiParameterRowOperation::CopyToUser => "Copy Parameter",
            GuiParameterRowOperation::Delete => "Delete Parameter",
            _ => "Edit Parameter",
        },
        GuiParameterAction::Text(edit) if edit.target.field == GuiParameterTextField::Name => {
            "Rename Parameter"
        }
        _ => "Edit Parameter",
    }
}

fn apply(
    sheet: &mut ParameterSheet,
    last_id: &mut u64,
    action: &GuiParameterAction,
) -> Result<(), String> {
    use GuiParameterAction as A;
    match action {
        A::GroupManagement(edit) => manage_group(sheet, edit),
        A::Add(creation) => add(sheet, next_id(last_id), creation),
        A::Row {
            parameter,
            operation,
            ..
        } => change_row(sheet, last_id, *parameter, *operation),
        A::Text(edit) => change_text(sheet, edit),
        other => apply_extended(sheet, other),
    }
}

fn apply_extended(sheet: &mut ParameterSheet, action: &GuiParameterAction) -> Result<(), String> {
    use GuiParameterAction as A;
    match action {
        A::Toggle {
            parameter,
            field,
            value,
            ..
        } => toggle(sheet, *parameter, *field, *value),
        A::Choices(edit) => apply_choices(sheet, edit),
        A::Tolerance(edit) => apply_tolerance(sheet, edit),
        A::Group(edit) => apply_group_join(sheet, edit),
        A::DeleteLinkedTable { table, .. } => sheet
            .delete_derived_table(*table)
            .map_err(|c| c.to_string()),
        _ => Err(unavailable(action)),
    }
}

fn apply_group_join(
    sheet: &mut ParameterSheet,
    edit: &oblikovati_gui::GuiParameterGroupEdit,
) -> Result<(), String> {
    edit.validate()?;
    join_group(sheet, edit.target.parameter, &edit.key.0)
}

fn apply_choices(
    sheet: &mut ParameterSheet,
    edit: &oblikovati_gui::GuiParameterChoiceEdit,
) -> Result<(), String> {
    edit.validate()?;
    let id = edit.target.parameter;
    let expressions = edit.choices.expressions.clone().unwrap_or_default();
    sheet
        .set_expression_list(id, expressions, edit.choices.allow_custom_values)
        .and_then(|()| sheet.set_custom_order(id, edit.choices.custom_order))
        .map_err(|cause| cause.to_string())
}

fn apply_tolerance(
    sheet: &mut ParameterSheet,
    edit: &oblikovati_gui::GuiParameterToleranceEdit,
) -> Result<(), String> {
    edit.validate()?;
    sheet
        .edit_tolerance(
            edit.target.parameter,
            edit.tolerance.clone(),
            edit.selection,
            edit.precision,
        )
        .map_err(|cause| cause.to_string())
}

fn next_id(last_id: &mut u64) -> u64 {
    *last_id += 1;
    *last_id
}

fn add(sheet: &mut ParameterSheet, id: u64, creation: &GuiParameterCreation) -> Result<(), String> {
    let name = &creation.name;
    match &creation.value {
        GuiParameterInitialValue::Numeric(source) => {
            sheet.insert_expression(id, name, USER_PARAM, source)
        }
        GuiParameterInitialValue::Text(text) => sheet.insert_text(id, name, text),
        GuiParameterInitialValue::Boolean(value) => sheet.insert_boolean(id, name, *value),
    }
    .map_err(|cause| cause.to_string())
}

fn change_row(
    sheet: &mut ParameterSheet,
    last_id: &mut u64,
    id: u64,
    op: GuiParameterRowOperation,
) -> Result<(), String> {
    match op {
        GuiParameterRowOperation::CopyToUser => sheet.copy_to_user(id, next_id(last_id)),
        GuiParameterRowOperation::Delete => sheet.remove(id),
        GuiParameterRowOperation::RemoveFromGroups => sheet.remove_from_all_groups(id),
        GuiParameterRowOperation::ClearValueList => sheet.clear_expression_list(id),
        _ => {
            return Err(format!(
                "parameter {id} operation {op:?}: expected the editor to open its own dialog"
            ));
        }
    }
    .map_err(|cause| cause.to_string())
}

fn change_text(sheet: &mut ParameterSheet, edit: &GuiParameterTextEdit) -> Result<(), String> {
    let id = edit.target.parameter;
    match edit.target.field {
        GuiParameterTextField::Name => sheet.rename(id, &edit.value),
        GuiParameterTextField::Equation => sheet.set_source(id, &edit.value),
        GuiParameterTextField::Comment => {
            sheet.edit_annotations(id, |notes| notes.comment.clone_from(&edit.value))
        }
    }
    .map_err(|cause| cause.to_string())
}

fn toggle(
    sheet: &mut ParameterSheet,
    id: u64,
    field: GuiParameterToggleField,
    value: bool,
) -> Result<(), String> {
    match field {
        GuiParameterToggleField::Boolean => sheet.set_boolean(id, value),
        GuiParameterToggleField::Key => sheet.edit_annotations(id, |notes| notes.is_key = value),
        GuiParameterToggleField::Export => {
            sheet.edit_annotations(id, |notes| notes.exposed_as_property = value)
        }
    }
    .map_err(|cause| cause.to_string())
}

fn join_group(sheet: &mut ParameterSheet, id: u64, key: &str) -> Result<(), String> {
    if sheet.group(key).is_none() {
        sheet.add_group(key, key, "").map_err(|e| e.to_string())?;
    }
    sheet.add_to_group(id, key).map_err(|e| e.to_string())
}

fn manage_group(sheet: &mut ParameterSheet, edit: &GuiParameterGroupAction) -> Result<(), String> {
    use GuiParameterGroupAction as G;
    edit.validate()?;
    match edit {
        G::Create {
            internal_name: n,
            display_name: d,
            client_id: c,
            ..
        } => sheet.add_group(n, d, c).map(|_| ()),
        G::Rename {
            internal_name: n,
            display_name: d,
            ..
        } => sheet.set_group_display_name(n, d),
        other => return remove_from_or_delete_group(sheet, other),
    }
    .map_err(|cause| cause.to_string())
}

fn remove_from_or_delete_group(
    sheet: &mut ParameterSheet,
    edit: &GuiParameterGroupAction,
) -> Result<(), String> {
    use GuiParameterGroupAction as G;
    match edit {
        G::Delete {
            internal_name: n,
            delete_parameters: del,
            ..
        } => sheet.delete_group(n, *del),
        G::RemoveMember {
            internal_name: n,
            parameter: p,
            ..
        } => sheet.remove_from_group(*p, n),
        _ => return Ok(()),
    }
    .map_err(|cause| cause.to_string())
}

fn parameters_xml(sheet: &ParameterSheet, key_only: bool) -> Result<String, String> {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<parameters>\n");
    for id in sheet.ids() {
        let detail = sheet.detail(*id).map_err(|cause| cause.0)?;
        if key_only && !detail.is_key {
            continue;
        }
        let info = &detail.parameter_info;
        xml.push_str(&format!(
            "  <parameter name=\"{}\" kind=\"{}\" expression=\"{}\"/>\n",
            escaped(&info.name),
            escaped(&info.kind),
            escaped(&info.expression),
        ));
    }
    xml.push_str("</parameters>\n");
    Ok(xml)
}

/// The text of an XML element or attribute; example: `escaped("a<b")` is `"a&lt;b"`.
pub(in crate::runtime) fn escaped(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
