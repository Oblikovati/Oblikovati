// SPDX-License-Identifier: GPL-2.0-only
//! Subdiv Check Model: a window that checks the cages of the subdivision bodies while the user edits
//! them, and the marks of the faults in the view (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiCommandState, PropertyPanelEvent};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.SubdivCheckModel";
const RESET: &str = "reset";
/// Half of the size of the mark of a vertex, in pixels.
const MARK: f64 = 6.0;

/// The state of the document for which the checks are correct, and the selection when it counts.
type CheckKey = (DocumentId, u64, Vec<String>);

/// What the view shows of a fault: its text, its middle, and the corners of its mark.
struct ShownFault {
    problem: String,
    at: [f64; 3],
    corners: Vec<[f64; 3]>,
    colour: [f32; 4],
    /// The sides of a ring around each corner. Without it, a line joins the corners.
    ring: Option<u32>,
}

/// The open window. Another tool does not close it.
#[derive(Default)]
pub(in crate::runtime) struct SubdivCheckWindow {
    fields: Vec<(String, PanelValue)>,
    key: Option<CheckKey>,
    faults: Vec<ShownFault>,
    /// `None` while no part is in front.
    panel: Option<PropertyPanelSpec>,
    /// The fault of the clicked row.
    marked: Option<usize>,
}

impl SubdivCheckWindow {
    fn take(&mut self, field: String, value: PanelValue) {
        // A row of the list has the index of its fault.
        if let Ok(row) = field.parse() {
            self.marked = Some(row);
            return;
        }
        if field == RESET {
            self.fields.clear();
        } else {
            self.fields.push((field, value));
        }
        (self.key, self.marked) = (None, None);
    }
}

/// A closed line around a pixel: a square for 4 `sides`, and a circle for many.
fn ring([x, y]: [i32; 2], sides: u32) -> Vec<[i32; 2]> {
    let corner = |index: u32| {
        let turn = std::f64::consts::TAU * (f64::from(index) + 0.5) / f64::from(sides);
        let move_by = |part: f64| (part * MARK * std::f64::consts::SQRT_2).round() as i32;
        [x + move_by(turn.cos()), y + move_by(turn.sin())]
    };
    (0..=sides).map(corner).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the window; `false` for each other command.
    pub(in crate::runtime) fn try_subdiv_check(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let front = self.workspace.active_document();
        front
            .and_then(|it| it.as_part())
            .ok_or("Subdiv Check Model: expected an open part")?;
        self.frame.subdiv_check.get_or_insert_default();
        self.status_message = "Subdiv Check Model: edit the forms and see their faults".into();
        self.refresh_subdiv_check();
        Ok(true)
    }

    pub(in crate::runtime) fn use_subdiv_check(
        &mut self,
        event: &PropertyPanelEvent,
    ) -> Result<(), String> {
        match event {
            PropertyPanelEvent::Ok | PropertyPanelEvent::Cancel => self.frame.subdiv_check = None,
            PropertyPanelEvent::FieldChanged { field_id, value } => {
                if let Some(window) = &mut self.frame.subdiv_check {
                    window.take(field_id.clone(), value.clone());
                }
                self.refresh_subdiv_check();
            }
            _ => {}
        }
        Ok(())
    }

    /// Check again after each change of the document, of the options, or of the selection that
    /// counts, and only then.
    pub(in crate::runtime) fn refresh_subdiv_check(&mut self) {
        let Some(mut window) = self.frame.subdiv_check.take() else {
            return;
        };
        let key = self.subdiv_check_key(&window);
        if window.key != key || key.is_none() {
            window.key = key;
            self.check_subdivs(&mut window);
        }
        self.frame.subdiv_check = Some(window);
    }

    fn subdiv_check_key(&mut self, window: &SubdivCheckWindow) -> Option<CheckKey> {
        let document = self.workspace.active_document()?;
        let part = document.as_part()?.document();
        let is_picked = part.checks_picked_forms(&window.fields);
        let state = (document.id(), document.generation());
        // An error of the selection comes again in the check, which tells it.
        let picked = is_picked.then(|| self.picked_items().unwrap_or_default());
        Some((state.0, state.1, picked.unwrap_or_default()))
    }

    fn check_subdivs(&mut self, window: &mut SubdivCheckWindow) {
        (window.faults, window.panel, window.marked) = (Vec::new(), None, None);
        if window.key.is_none() {
            return;
        }
        let forms = self.checked_forms(&window.fields).unwrap_or_else(|cause| {
            self.status_message = format!("Subdiv Check Model: {cause}");
            Vec::new()
        });
        self.show_faults(window, &forms);
    }

    fn show_faults(&self, window: &mut SubdivCheckWindow, forms: &[u64]) {
        let front = self.workspace.active_document();
        let Some(part) = front.and_then(|it| it.as_part()) else {
            return;
        };
        let found = part.document().cage_faults(&window.fields, forms);
        let panel = part
            .document()
            .subdiv_check_panel(COMMAND, &window.fields, &found);
        window.panel = Some(panel);
        let shown = found.faults.into_iter().map(|it| ShownFault {
            problem: it.problem,
            at: it.at,
            corners: it.corners,
            colour: it.mark.color,
            ring: it.mark.ring,
        });
        window.faults = shown.collect();
    }

    /// The features whose subdivision bodies the view shows, or the selected ones of them.
    fn checked_forms(&mut self, fields: &[(String, PanelValue)]) -> Result<Vec<u64>, String> {
        let no_part = "expected an open part";
        let id = self.workspace.active_document_id().ok_or(no_part)?;
        let front = self.workspace.active_document().and_then(|it| it.as_part());
        let is_picked = front.is_some_and(|it| it.document().checks_picked_forms(fields));
        let picked = match is_picked {
            true => Some(self.picked_form_ids()?),
            false => None,
        };
        let evaluated = self.workspace.evaluate_part(id);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let front = self.workspace.active_document().and_then(|it| it.as_part());
        let part = front.ok_or(no_part)?.document();
        Ok(evaluated.checked_cage_forms(part, picked.as_deref()))
    }

    fn picked_form_ids(&mut self) -> Result<Vec<u64>, String> {
        let bodies = self.picked_bodies()?;
        Ok(bodies.iter().map(|it| it.feature_id).collect())
    }

    pub(in crate::runtime) fn apply_subdiv_check(&self, commands: &mut GuiCommandState) {
        let Some(window) = &self.frame.subdiv_check else {
            return;
        };
        commands.subdiv_check.clone_from(&window.panel);
        for fault in &window.faults {
            self.draw_cage_fault(fault, commands);
        }
        let marked = window.marked.and_then(|row| window.faults.get(row));
        if let Some((fault, at)) = marked.and_then(|it| Some((it, self.badge_pixel(it.at)?))) {
            let label = (vec![at], fault.colour, fault.problem.clone());
            commands.backed_labels.push(label);
        }
    }

    fn draw_cage_fault(&self, fault: &ShownFault, commands: &mut GuiCommandState) {
        let corners = fault.corners.iter().map(|at| self.badge_pixel(*at));
        let Some(mut line) = corners.collect::<Option<Vec<_>>>() else {
            return;
        };
        let lines = match fault.ring {
            Some(sides) => line.iter().map(|at| ring(*at, sides)).collect(),
            None => {
                line.push(line[0]);
                vec![line]
            }
        };
        let drawn = lines.into_iter();
        let drawn = drawn.map(|it| (it, fault.colour, String::new()));
        commands.gizmo_lines.extend(drawn);
    }
}

#[cfg(test)]
#[path = "subdiv_check_tests.rs"]
mod tests;
