// SPDX-License-Identifier: GPL-2.0-only
//! Patch Precision: the user selects surfaces and types the number of isoparms on each span. The
//! tool has no panel, thus the numbers come from the Command Window (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.PatchPrecision";
const PICK: &str = "Select surfaces for the number of curves per patch";

/// The numbers of curves along U and along V that the user typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PrecisionEntry {
    numbers: [i64; 2],
    /// The numbers are added to the ones that the surface has.
    is_relative: bool,
}

/// The running tool.
pub(super) struct PrecisionTool {
    document: DocumentId,
    /// The surfaces that wait for numbers, as `body:<key>`.
    bodies: Vec<String>,
    /// The numbers that wait for a surface.
    typed: Option<PrecisionEntry>,
    /// A number without a letter is added to the present one.
    is_relative: bool,
}

/// What a line of the Command Window tells the tool.
#[derive(Debug, PartialEq)]
enum PrecisionLine {
    /// Only the entry mode: whether it is relative.
    Mode(bool),
    Numbers(PrecisionEntry),
}

/// `None` for a line that is a command.
fn read_line(line: &str, is_relative: bool) -> Option<PrecisionLine> {
    let mut words: Vec<&str> = line.split([' ', ',']).filter(|it| !it.is_empty()).collect();
    let mode = words.first().and_then(|word| mode_of(word));
    if mode.is_some() {
        words.remove(0);
    }
    let is_relative = mode.unwrap_or(is_relative);
    let numbers: Option<Vec<i64>> = words.iter().map(|word| word.parse().ok()).collect();
    let numbers = match numbers?[..] {
        [] => return mode.map(PrecisionLine::Mode),
        [both] => [both; 2],
        [u, v] => [u, v],
        _ => return None,
    };
    Some(PrecisionLine::Numbers(PrecisionEntry {
        numbers,
        is_relative,
    }))
}

fn mode_of(word: &str) -> Option<bool> {
    match word.to_ascii_uppercase().as_str() {
        "A" | "ABS" => Some(false),
        "R" | "REL" => Some(true),
        _ => None,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The surfaces that are already selected need only the number.
    pub(super) fn try_precision_command(&mut self, command: &str) -> Result<bool, String> {
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let Some(document) = part.map(|it| it.id()).filter(|_| command == COMMAND) else {
            return Ok(false);
        };
        let picked = self.picked_bodies()?.into_iter();
        let bodies = picked.map(|body| format!("body:{}", body.key)).collect();
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.locators.precision = Some(PrecisionTool {
            document,
            bodies,
            typed: None,
            is_relative: false,
        });
        self.ask_precision_number();
        Ok(true)
    }

    pub(in crate::runtime) fn precision_runs(&self) -> bool {
        let front = self.workspace.active_document_id();
        let tool = self.frame.locators.precision.as_ref();
        tool.is_some_and(|tool| Some(tool.document) == front)
    }

    fn ask_precision_number(&mut self) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let prompt = part.and_then(|part| part.document().locator_prompt(COMMAND, 0, &[]));
        self.status_message = prompt.unwrap_or(PICK).into();
    }

    /// Give a click in the view to the tool; `false` when it does not run.
    pub(super) fn press_precision(&mut self, position: [i32; 2]) -> bool {
        if !self.precision_runs() {
            return false;
        }
        let picked = self
            .pick_sight(position)
            .and_then(|((ray, spans), aperture)| {
                let sight = ([ray.origin, ray.direction], spans.as_slice(), aperture);
                let found = self.workspace.pick_locator_anchor((COMMAND, 0, &[]), sight);
                found.map_err(|cause| cause.to_string())
            });
        let used = picked.and_then(|body| match body {
            Some(body) => self.take_precision_body(body),
            None => Ok(()),
        });
        if let Err(reason) = used {
            self.status_message = reason;
        }
        true
    }

    /// Numbers that the user typed first go to this surface at once.
    pub(super) fn take_precision_body(&mut self, body: String) -> Result<(), String> {
        let Some(tool) = &mut self.frame.locators.precision else {
            return Ok(());
        };
        if let Some(entry) = tool.typed {
            return self.set_precision(&[body], entry);
        }
        if !tool.bodies.contains(&body) {
            tool.bodies.push(body);
        }
        self.ask_precision_number();
        Ok(())
    }

    /// The reason of a refusal, which is empty for a correct line; `None` for a command.
    pub(in crate::runtime) fn type_precision(&mut self, line: &str) -> Option<String> {
        if !self.precision_runs() {
            return None;
        }
        let tool = self.frame.locators.precision.as_mut()?;
        let done = match read_line(line, tool.is_relative)? {
            PrecisionLine::Mode(is_relative) => {
                tool.is_relative = is_relative;
                self.ask_precision_number();
                Ok(())
            }
            PrecisionLine::Numbers(entry) => self.take_precision_number(entry),
        };
        Some(done.err().unwrap_or_default())
    }

    /// Without a surface the numbers wait for the next click.
    fn take_precision_number(&mut self, entry: PrecisionEntry) -> Result<(), String> {
        let Some(tool) = &mut self.frame.locators.precision else {
            return Ok(());
        };
        let bodies = std::mem::take(&mut tool.bodies);
        if bodies.is_empty() {
            tool.typed = Some(entry);
            self.status_message = PICK.into();
            return Ok(());
        }
        self.set_precision(&bodies, entry)
    }

    /// One step of the history for all surfaces. The tool stays for the next ones.
    fn set_precision(&mut self, bodies: &[String], entry: PrecisionEntry) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or("Patch Precision: expected an open part")?;
        let changed = self
            .workspace
            .edit_part(document, "Patch Precision", |part| {
                part.set_patch_precision(bodies, entry.numbers, entry.is_relative)
            });
        changed.map_err(|cause| cause.to_string())?;
        self.refresh_locators();
        self.status_message = match bodies {
            [_] => "Patch Precision: 1 surface changed".into(),
            _ => format!("Patch Precision: {} surfaces changed", bodies.len()),
        };
        Ok(())
    }

    /// Escape ends the tool.
    pub(super) fn end_precision(&mut self) -> bool {
        let runs = self.frame.locators.precision.take().is_some();
        if runs {
            self.status_message = "Ready".into();
        }
        runs
    }
}

#[cfg(test)]
#[path = "locator_precision_tests.rs"]
mod tests;
