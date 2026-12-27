// SPDX-License-Identifier: GPL-2.0-only
//! What the user does with a dimension of the sheet: its editor, and its menu (#4434).

use super::{TEXT_REACH_MM, commands::GENERAL_DIMENSION, pick, sheet_menu::SheetMenu};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_gui::{
    GuiDrawingSheetAction as Sheet, GuiSheetPick, GuiShellAction, GuiViewportMenuRow as Row,
};
use oblikovati_workspace::DocumentFiles;

/// The fields of the arrowheads, with the labels of the menu.
const ARROWHEADS: [(&str, &str); 2] = [
    ("first_inside", "1st Arrowhead Inside"),
    ("second_inside", "2nd Arrowhead Inside"),
];

/// The field of the editor that is a choice for the next dimensions.
const WHEN_CREATED: &str = "when_created";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_dimension_editor(&mut self, name: &str) -> Result<(), String> {
        let spec = self.workspace.edit_dimension_in_repl(name);
        let spec = spec.map_err(|cause| cause.to_string())?;
        let asks = spec.sections.iter().flat_map(|section| &section.controls).any(
            |control| matches!(control, PanelControlSpec::Toggle { id, .. } if id == WHEN_CREATED),
        );
        self.shell.open_property_panel(spec);
        if !asks {
            return Ok(());
        }
        let opens = PanelValue::Toggle(!self.frame.places_dimension_only);
        self.give_text_field(WHEN_CREATED, opens)
    }

    /// The editor asks if it opens for the next dimensions. The answer stays also after Cancel,
    /// because it is not a value of the dimension.
    pub(in crate::runtime) fn keep_editor_choice(&mut self, field: &str, value: &PanelValue) {
        if let (WHEN_CREATED, PanelValue::Toggle(opens)) = (field, value) {
            self.frame.places_dimension_only = !opens;
        }
    }

    pub(in crate::runtime::shell_actions) fn edit_sheet_dimension(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        self.dismiss_all_domain_panels(true);
        self.open_dimension_editor(name)
    }

    pub(super) fn edit_dimension_at(&mut self, at: [f64; 2]) -> bool {
        let Some(name) = self.dimension_at(at) else {
            return false;
        };
        if let Err(reason) = self.open_dimension_editor(&name) {
            self.status_message = reason;
        }
        true
    }

    /// The dimension whose text is under the pointer.
    pub(super) fn dimension_at(&self, at: [f64; 2]) -> Option<String> {
        let scene = self.active_sheet()?;
        let texts = scene.dimensions.iter();
        let near = texts.map(|(name, text)| (pick::distance(*text, at), name));
        let (gap, name) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
        (gap <= TEXT_REACH_MM).then(|| name.clone())
    }

    pub(super) fn dimension_menu(&mut self, click: &GuiSheetPick) -> Option<SheetMenu> {
        // An ordinate has the same editor, but its own options.
        if let Some(menu) = self.ordinate_menu_at(click) {
            return Some(menu);
        }
        let name = self.dimension_at(click.sheet_mm)?;
        let panel = self.workspace.drawing_dimension_panel(&name)?;
        let mut rows = dimension_rows(click.drawing, &name, &panel);
        rows.extend(self.dimension_change_rows(click.drawing, &name));
        self.frame.sheet_tool.select_dimension(Some(name));
        Some((Vec::new(), rows))
    }

    /// Change fields of a dimension as the user does it in its editor.
    pub(in crate::runtime::shell_actions) fn set_dimension(
        &mut self,
        name: &str,
        fields: &[(&'static str, PanelValue)],
    ) -> Result<(), String> {
        self.dismiss_all_domain_panels(true);
        if self.is_in_baseline_set(name) {
            let changed = self.workspace.show_baseline_set(name, fields);
            changed.map_err(|cause| cause.to_string())?;
            return self.sync_display_from_workspace().map(drop);
        }
        self.open_dimension_editor(name)?;
        for (field, value) in fields {
            self.give_text_field(field, value.clone())?;
        }
        self.commit_panel_tool(false);
        Ok(())
    }

    /// The rows of the menu while the command for dimensions runs.
    pub(super) fn dimension_command_rows(&self, drawing: u64) -> Vec<Row> {
        if !self.runs_general_dimension() {
            return Vec::new();
        }
        let toggle = Sheet::ToggleDimensionEditor { drawing };
        let mut rows = vec![Row {
            checked: !self.frame.places_dimension_only,
            ..Row::new(
                "Edit Dimension When Created",
                GuiShellAction::DrawingSheet(toggle),
            )
        }];
        rows.extend(self.dimension_type_rows(drawing));
        rows
    }

    pub(super) fn runs_general_dimension(&self) -> bool {
        let running = self.frame.sheet_tool.command;
        running.is_some_and(|command| command.id == GENERAL_DIMENSION)
    }

    /// OK in the menu ends the command; `false` when it does not run or when its editor is open.
    pub(in crate::runtime::shell_actions) fn finish_dimensions(&mut self) -> bool {
        self.runs_general_dimension() && self.end_sheet_command()
    }

    /// After OK in the editor of a new dimension, the command asks for the next geometry.
    pub(in crate::runtime) fn continue_dimensions(&mut self) {
        if self.runs_general_dimension() && self.workspace.repl().active_tool().is_none() {
            self.show_sheet_prompt();
        }
    }
}

fn dimension_rows(drawing: u64, name: &str, panel: &PropertyPanelSpec) -> Vec<Row> {
    let menu = DimensionMenu {
        drawing,
        name,
        panel,
    };
    let edit = Sheet::EditDimension {
        drawing,
        dimension: name.to_owned(),
    };
    vec![
        Row::group("Options", menu.option_rows()),
        Row::group("Precision", menu.precision_rows()),
        Row::new("Edit", GuiShellAction::DrawingSheet(edit)),
    ]
}

/// The rows that give fields of the editor a new value without the editor.
struct DimensionMenu<'a> {
    drawing: u64,
    name: &'a str,
    panel: &'a PropertyPanelSpec,
}

impl DimensionMenu<'_> {
    fn row(&self, label: &str, fields: Vec<(&'static str, PanelValue)>, checked: bool) -> Row {
        let action = Sheet::SetDimension {
            drawing: self.drawing,
            dimension: self.name.to_owned(),
            fields,
        };
        Row {
            checked,
            ..Row::new(label, GuiShellAction::DrawingSheet(action))
        }
    }

    fn controls(&self) -> impl Iterator<Item = &PanelControlSpec> {
        let sections = self.panel.sections.iter();
        sections.flat_map(|section| &section.controls)
    }

    fn is_on(&self, field: &str) -> bool {
        self.controls().any(
            |control| matches!(control, PanelControlSpec::Toggle { id, checked, .. } if id == field && *checked),
        )
    }

    fn option_rows(&self) -> Vec<Row> {
        let both = ARROWHEADS.iter().all(|(field, _)| self.is_on(field));
        let all = ARROWHEADS.map(|(field, _)| (field, PanelValue::Toggle(!both)));
        let turn = |field: &'static str, label: &str| {
            let now = self.is_on(field);
            self.row(label, vec![(field, PanelValue::Toggle(!now))], now)
        };
        let mut rows = vec![self.row("Arrowheads Inside", all.to_vec(), both)];
        rows.extend(ARROWHEADS.map(|(field, label)| turn(field, label)));
        rows.push(turn("leader", "Leader"));
        rows
    }

    fn precision_rows(&self) -> Vec<Row> {
        let places = self.controls().find_map(|control| match control {
            PanelControlSpec::EnumChoice {
                id,
                options,
                selected,
                ..
            } if id == "precision" => Some((options, selected)),
            _ => None,
        });
        let Some((options, selected)) = places else {
            return Vec::new();
        };
        let row = |label: &String| {
            let value = PanelValue::Choice(label.clone());
            self.row(label, vec![("precision", value)], label == selected)
        };
        options.iter().map(row).collect()
    }
}
