// SPDX-License-Identifier: GPL-2.0-only
//! The editor of the member table as an interactive tool.

use super::{
    COMMAND, TABLE_VALUE,
    draft::{IpartDraft, OTHER, PARAMETERS, TABS},
    panel::{panel, set_naming},
};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelValue, PropertyPanelSpec, ToolPick, ToolStepOutcome,
};
use std::collections::BTreeMap;

const PROMPT: &str = "Choose the columns of the table and enter the values of each member";

/// The open tab and the identity of the chosen item in it.
pub(super) struct Choice {
    pub(super) tab: &'static str,
    pub(super) item: String,
}

pub(super) struct IpartAuthor {
    draft: IpartDraft,
    choice: Choice,
}

impl IpartAuthor {
    pub(super) fn new(draft: IpartDraft) -> Self {
        let mut author = Self {
            draft,
            choice: Choice {
                tab: PARAMETERS,
                item: String::new(),
            },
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

    fn edit(&mut self, field: &str, value: PanelValue) -> Result<(), String> {
        if let Some(cell) = field.strip_prefix("cell/") {
            return self.draft.edit_cell(cell, value);
        }
        match (field, value) {
            ("tab", PanelValue::Choice(name)) => self.open_tab(&name),
            ("item", PanelValue::Choice(label)) => self.choose(&label),
            ("add", _) => self.draft.add(&self.choice.item),
            ("remove", _) => self.remove(),
            ("add_value", _) => {
                self.choice.item = self.draft.table.add_other_column();
                Ok(())
            }
            ("header", PanelValue::Text(name)) => self.rename(&name),
            (field, PanelValue::Choice(action)) => match field.strip_prefix("row/") {
                Some(row) => self.draft.edit_row(row, &action),
                None => Err(format!("field {field:?}: expected a row of the table")),
            },
            (field, PanelValue::Text(value)) => {
                set_naming(&mut self.draft.table.naming, field, &value)
            }
            (field, value) => Err(format!("field {field:?}: unexpected value {value:?}")),
        }
    }

    fn only_in_the_panel(input: impl std::fmt::Debug) -> ToolStepOutcome {
        ToolStepOutcome::Rejected {
            reason: format!("{COMMAND} {input:?}: expected an input in the iPart Author panel"),
        }
    }
}

impl InteractiveTool for IpartAuthor {
    fn command_id(&self) -> &str {
        COMMAND
    }

    fn prompt(&self) -> &str {
        PROMPT
    }

    fn options(&self) -> &[&str] {
        &[]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        panel(&self.draft, &self.choice)
    }

    fn on_viewport_pick(&mut self, pick: ToolPick) -> ToolStepOutcome {
        Self::only_in_the_panel(pick)
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        match self.edit(field_id, value) {
            Ok(()) => ToolStepOutcome::Continue {
                prompt: PROMPT.into(),
                message: None,
            },
            Err(reason) => ToolStepOutcome::Rejected { reason },
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Keyword(word) if ["OK", "DONE"].contains(&word.as_str()) => {
                self.on_enter()
            }
            other => Self::only_in_the_panel(other),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        match self.panel_spec().diagnostics.into_iter().next() {
            Some(problem) => ToolStepOutcome::Rejected {
                reason: problem.message,
            },
            None => ToolStepOutcome::Committed {
                message: "Stored the iPart table".into(),
            },
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Cancelled Create iPart".into(),
        }
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        // A table has only texts and numbers, thus the encoder has nothing to refuse.
        let table = serde_json::to_string(&self.draft.table).unwrap_or_default();
        BTreeMap::from([(TABLE_VALUE.to_owned(), PanelValue::Text(table))])
    }
}
