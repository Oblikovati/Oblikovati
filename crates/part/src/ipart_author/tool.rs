// SPDX-License-Identifier: GPL-2.0-only
//! The editor of the member table as an interactive tool.

use super::{
    COMMAND, TABLE_VALUE,
    draft::{IpartDraft, OTHER, PARAMETERS, TABS},
    panel::{OPTIONS, naming_page, panel, set_naming},
};
use crate::{
    document_editor::{DocumentEditor, EditorValues},
    ipart_factory::IpartNamingOptions,
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};

/// The open tab and the identity of the chosen item in it.
pub(super) struct Choice {
    pub(super) tab: &'static str,
    pub(super) item: String,
}

pub(super) struct IpartAuthor {
    draft: IpartDraft,
    choice: Choice,
    /// The naming options while their page is open in the place of the table.
    naming: Option<IpartNamingOptions>,
}

impl IpartAuthor {
    pub(super) fn new(draft: IpartDraft) -> Self {
        let mut author = Self {
            draft,
            choice: Choice {
                tab: PARAMETERS,
                item: String::new(),
            },
            naming: None,
        };
        author.choose_first();
        author
    }

    fn choose_first(&mut self) {
        let first = self.draft.items(self.choice.tab).into_iter().next();
        self.choice.item = first.map(|(_, id)| id).unwrap_or_default();
    }

    fn open_tab(&mut self, name: &str) -> Result<(), String> {
        let tab = TABS.into_iter().find(|tab| *tab == name);
        self.choice.tab = tab.ok_or_else(|| format!("tab {name:?}: expected one of {TABS:?}"))?;
        self.choose_first();
        Ok(())
    }

    fn choose(&mut self, label: &str) -> Result<(), String> {
        let items = self.draft.items(self.choice.tab);
        let found = items.into_iter().find(|(name, _)| name == label);
        let expected = || format!("item {label:?}: expected an item of {}", self.choice.tab);
        self.choice.item = found.ok_or_else(expected)?.1;
        Ok(())
    }

    fn remove(&mut self) -> Result<(), String> {
        let item = &self.choice.item;
        if !self.draft.table.remove_column(item) {
            return Err(format!("{item:?}: expected a column of the table"));
        }
        if self.choice.tab == OTHER {
            self.choose_first();
        }
        Ok(())
    }

    fn rename(&mut self, name: &str) -> Result<(), String> {
        let renamed = self
            .draft
            .table
            .rename_other_column(&self.choice.item, name);
        let expected = || format!("item name {name:?}: expected a text");
        renamed.then_some(()).ok_or_else(expected)
    }

    fn change(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        if let Some(naming) = &mut self.naming {
            return change_naming(naming, field, &value);
        }
        if let Some(cell) = field.strip_prefix("cell/") {
            return self.draft.edit_cell(cell, value);
        }
        self.change_table_field(field, value)
    }

    fn change_table_field(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        match (field, value) {
            (OPTIONS, _) => self.naming = Some(self.draft.table.naming.clone()),
            ("tab", PanelValue::Choice(name)) => return self.open_tab(&name),
            ("item", PanelValue::Choice(label)) => return self.choose(&label),
            ("add", _) => return self.draft.add(&self.choice.item),
            ("remove", _) => return self.remove(),
            ("add_value", _) => self.choice.item = self.draft.table.add_other_column(),
            ("header", PanelValue::Text(name)) => return self.rename(&name),
            (f, PanelValue::Choice(act)) => return self.change_row_action(f, &act),
            (f, val) => return Err(format!("field {f:?}: unexpected value {val:?}")),
        }
        Ok(())
    }

    fn change_row_action(&mut self, field: &str, action: &str) -> Result<(), String> {
        match field.strip_prefix("row/") {
            Some(row) => self.draft.edit_row(row, action),
            None => Err(format!("field {field:?}: expected a row of the table")),
        }
    }
}

fn change_naming(
    naming: &mut IpartNamingOptions,
    field: &str,
    value: &PanelValue,
) -> Result<(), String> {
    match value {
        PanelValue::Text(text) => set_naming(naming, field, text),
        other => Err(format!("field {field:?}, {other:?}: expected a text")),
    }
}

impl DocumentEditor for IpartAuthor {
    const COMMAND: &'static str = COMMAND;
    const NAME: &'static str = "Create iPart";
    const PROMPT: &'static str =
        "Choose the columns of the table and enter the values of each member";
    const DONE: &'static str = "Stored the iPart table";

    fn panel(&self) -> PropertyPanelSpec {
        match &self.naming {
            Some(naming) => naming_page(naming),
            None => panel(&self.draft, &self.choice),
        }
    }

    fn leave_page(&mut self, keep: bool) -> bool {
        let Some(naming) = self.naming.take() else {
            return false;
        };
        if keep {
            self.draft.table.naming = naming;
        }
        true
    }

    fn edit(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        self.change(field, value)
    }

    fn values(&self) -> EditorValues {
        // A table has only texts and numbers, thus the encoder has nothing to refuse.
        let table = serde_json::to_string(&self.draft.table).unwrap_or_default();
        EditorValues::from([(TABLE_VALUE.to_owned(), PanelValue::Text(table))])
    }
}
