// SPDX-License-Identifier: GPL-2.0-only
//! Check Model: its options, the list of the problems, and the mark of the one that the user
//! looks at (#4405).

use super::{PICKED, cleanup::ChangedFields};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::GuiCommandState;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Inspect.CheckModel";
/// The buttons of the two panels.
const CHECK: &str = "check";
const OPTIONS: &str = "options";
const ALWAYS_OPEN: &str = "alwaysOpenOptions";
/// Half of the size of the mark, in pixels.
const MARK: i32 = 7;

/// What the view shows of a problem.
struct MarkedDefect {
    problem: String,
    at: [f64; 3],
    surface: String,
}

/// The list of the problems and their places.
type Results = (PropertyPanelSpec, Vec<MarkedDefect>);

/// The open panel of Check Model.
pub(super) struct ModelCheck {
    document: DocumentId,
    fields: ChangedFields,
    /// The problems of the last check; `None` while the panel shows the options.
    results: Option<Results>,
    /// The problem of the clicked row.
    marked: Option<usize>,
}

impl ModelCheck {
    fn new(document: DocumentId) -> Self {
        Self {
            document,
            fields: Vec::new(),
            results: None,
            marked: None,
        }
    }

    /// The tool already has the options of a check, and the user does not want to see them each time.
    fn runs_at_once(&self) -> bool {
        let always = self
            .fields
            .iter()
            .rev()
            .find(|(field, _)| field == ALWAYS_OPEN);
        let is_open = always.is_some_and(|(_, value)| *value == PanelValue::Toggle(true));
        !self.fields.is_empty() && !is_open
    }

    fn marked_defect(&self) -> Option<&MarkedDefect> {
        self.results.as_ref()?.1.get(self.marked?)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_model_check(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let document = self.workspace.active_document_id();
        let mut check = document.map(|document| self.first_model_check(document));
        let panel = check.as_ref().and_then(|it| self.model_check_spec(it));
        let mut panel = panel.ok_or("Check Model: expected an open part")?;
        self.status_message = "Set the checks, and click Check".into();
        if let Some(check) = check.as_mut().filter(|check| check.runs_at_once()) {
            self.find_model_defects(check);
            panel = self.model_check_spec(check).unwrap_or(panel);
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.model_check = check;
        self.shell.open_property_panel(panel);
        Ok(true)
    }

    /// A document keeps the options of its last check.
    fn first_model_check(&self, document: DocumentId) -> ModelCheck {
        let last = self.frame.locators.last_check.as_ref();
        let fields = last.filter(|(owner, _)| *owner == document);
        ModelCheck {
            fields: fields.map(|(_, fields)| fields.clone()).unwrap_or_default(),
            ..ModelCheck::new(document)
        }
    }

    fn model_check_spec(&self, check: &ModelCheck) -> Option<PropertyPanelSpec> {
        let part = self.workspace.active_document()?.as_part()?.document();
        Some(match &check.results {
            Some((list, _)) => list.clone(),
            None => part.model_check_panel(COMMAND, &check.fields),
        })
    }

    pub(super) fn model_check_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let is_shown = spec.is_some_and(|spec| spec.command_id == COMMAND);
        is_shown && self.frame.locators.model_check.is_some()
    }

    /// `false` when another panel is open.
    pub(super) fn edit_model_check(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.model_check_is_open() {
            return false;
        }
        let Some(mut check) = self.frame.locators.model_check.take() else {
            return false;
        };
        match field {
            CHECK => self.find_model_defects(&mut check),
            OPTIONS => check.results = None,
            row if check.results.is_some() => self.show_model_defect(&mut check, row),
            _ => check.fields.push((field.to_owned(), value.clone())),
        }
        if let Some(panel) = self.model_check_spec(&check) {
            self.shell.update_property_panel(panel);
        }
        self.frame.locators.model_check = Some(check);
        true
    }

    fn find_model_defects(&mut self, check: &mut ModelCheck) {
        check.marked = None;
        // The button is a field without an effect, thus the list also tells that a check was made.
        let mut fields = check.fields.clone();
        fields.retain(|(field, _)| field != CHECK);
        fields.push((CHECK.to_owned(), PanelValue::Toggle(true)));
        self.frame.locators.last_check = Some((check.document, fields));
        match self.model_check_results(check) {
            Ok(results) => {
                self.status_message = format!("Check Model: {} problems", results.1.len());
                check.results = Some(results);
            }
            Err(cause) => self.status_message = cause,
        }
    }

    fn model_check_results(&mut self, check: &ModelCheck) -> Result<Results, String> {
        let picked = self.selected_model_items().to_vec();
        let evaluated = self.workspace.evaluate_part(check.document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let front = self.workspace.active_document().and_then(|it| it.as_part());
        let part = front
            .ok_or("Check Model: expected an open part")?
            .document();
        let found = evaluated.model_defects(part, &check.fields, &picked);
        let found = found.map_err(|cause| cause.to_string())?;
        let list = part.model_check_results(COMMAND, &found);
        let marked = found.into_iter().map(|it| MarkedDefect {
            problem: it.problem,
            at: it.at,
            surface: it.surface,
        });
        Ok((list, marked.collect()))
    }

    /// Select the surface of the clicked row, and mark the place of its problem.
    fn show_model_defect(&mut self, check: &mut ModelCheck, row: &str) {
        check.marked = row.parse().ok();
        if let Some(surface) = check.marked_defect().map(|it| it.surface.clone()) {
            self.select_items(vec![surface]);
            self.report_model_selection();
        }
    }

    /// OK closes the panel, and the mark goes with it.
    pub(super) fn close_model_check(&mut self) -> bool {
        let is_open = self.model_check_is_open();
        if is_open {
            self.frame.locators.model_check = None;
            self.shell.close_property_panel();
        }
        is_open
    }

    pub(super) fn draw_model_defect(&self, commands: &mut GuiCommandState) {
        let check = self.frame.locators.model_check.as_ref();
        let front = self.workspace.active_document_id();
        let check = check.filter(|check| Some(check.document) == front);
        let Some(defect) = check.and_then(ModelCheck::marked_defect) else {
            return;
        };
        let Some(at) = self.badge_pixel(defect.at) else {
            return;
        };
        for [dx, dy] in [[MARK, MARK], [MARK, -MARK]] {
            let ends = [[at[0] - dx, at[1] - dy], [at[0] + dx, at[1] + dy]];
            let line = (ends.to_vec(), PICKED, String::new());
            commands.gizmo_lines.push(line);
        }
        let label = (vec![at], PICKED, defect.problem.clone());
        commands.backed_labels.push(label);
    }
}

#[cfg(test)]
#[path = "locator_model_check_tests.rs"]
mod tests;
