// SPDX-License-Identifier: GPL-2.0-only
//! Transform CV: move, turn or scale the picked control vertices (CVs) of surfaces in the
//! directions of the part, of the surface or of the view (#4405). Each surface gets one CV Sculpt
//! feature, thus its history stays.

mod apply;
mod choices;
mod drag;
mod motion;

use super::object_move::typed_step;
use crate::runtime::{DesktopRuntime, view_tools::TypedNumbers};
use choices::{Choices, PivotAt, Transform};
use motion::{Motion, Place};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.EditCvs";
const NAME: &str = "Transform CV";

/// The running tool with the choices in its panel, and the drag that runs.
#[derive(Default)]
pub(in crate::runtime) struct CvTransform {
    choices: Option<Choices>,
    held: Option<drag::HeldCvs>,
}

impl CvTransform {
    pub(in crate::runtime) fn stop(&mut self) {
        *self = Self::default();
    }

    pub(in crate::runtime) fn is_running(&self) -> bool {
        self.choices.is_some()
    }

    /// The numbers of a line; `None` when the tool does not run or when the line is a command.
    pub(in crate::runtime) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        self.choices.as_ref().and_then(|_| TypedNumbers::read(line))
    }
}

/// X, Y and Z. One number counts for all axes, and a missing factor is 1.
fn typed_factors(numbers: &[f64]) -> Result<[f64; 3], String> {
    let factors = match *numbers {
        [x, y] => [x, y, 1.0],
        _ => typed_step(numbers)?,
    };
    if factors.contains(&0.0) {
        return Err(format!("{numbers:?}: expected factors that are not 0"));
    }
    Ok(factors)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run the command of this module; `false` when `command` is another command.
    pub(in crate::runtime) fn try_cv_transform_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        if self.reference_is_picked()? {
            self.status_message = format!("{NAME}: {}", super::cv_moves::REFERENCE);
            return Ok(true);
        }
        let choices = Choices::default();
        self.pick_as(choices.pick_command());
        self.status_message = format!("{NAME}: {}", choices.prompt());
        self.shell.open_property_panel(choices.panel(COMMAND));
        self.frame.cv_transform.choices = Some(choices);
        Ok(true)
    }

    pub(in crate::runtime) fn transform_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        self.frame.cv_transform.is_running() && spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_transform_panel(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        if !self.transform_panel_is_open() {
            return false;
        }
        let Some(mut choices) = self.frame.cv_transform.choices.clone() else {
            return false;
        };
        let is_known = choices.edit(field, value);
        if is_known {
            self.pick_as(choices.pick_command());
            self.show_transform(choices);
        }
        is_known
    }

    fn show_transform(&mut self, choices: Choices) {
        self.status_message = format!("{NAME}: {}", choices.prompt());
        self.shell.update_property_panel(choices.panel(COMMAND));
        self.frame.cv_transform.choices = Some(choices);
    }

    /// The typed lines and the drags made the changes before OK.
    pub(in crate::runtime) fn commit_transform_panel(&mut self, keep_open: bool) -> bool {
        let is_open = self.transform_panel_is_open();
        if is_open && !keep_open {
            self.shell.close_property_panel();
            self.end_cv_transform();
        }
        is_open
    }

    pub(in crate::runtime) fn end_cv_transform(&mut self) -> bool {
        let runs = self.frame.cv_transform.is_running();
        if runs {
            self.frame.cv_transform.stop();
            self.frame.pick_tools.stop();
            self.status_message = "Ready".into();
        }
        runs
    }

    fn running_choices(&self) -> Result<Choices, String> {
        let choices = self.frame.cv_transform.choices.clone();
        choices.ok_or_else(|| format!("{NAME}: expected a running tool, got none"))
    }

    /// Change the picked CVs by the typed numbers, as one undo step.
    pub(in crate::runtime) fn type_in_transform(
        &mut self,
        typed: &TypedNumbers,
    ) -> Result<(), String> {
        let choices = self.running_choices()?;
        let values = match choices.transform.motion() {
            Motion::Stretch => typed_factors(typed.numbers())?,
            Motion::Step | Motion::Turn => typed_step(typed.numbers())?,
        };
        match choices.transform {
            Transform::Pivot => self.type_pivot(choices, values, typed.is_relative()),
            _ => self.transform_cvs(&choices, values, !typed.is_relative()),
        }
    }

    /// A relative entry is a step from the present pivot.
    fn type_pivot(
        &mut self,
        choices: Choices,
        values: Place,
        is_relative: bool,
    ) -> Result<(), String> {
        let place = match is_relative {
            true => {
                Motion::Step.apply(self.present_pivot(&choices)?, motion::WORLD, values, values)
            }
            false => values,
        };
        self.put_pivot(choices, place);
        Ok(())
    }

    /// The place is in mm.
    fn put_pivot(&mut self, mut choices: Choices, place: Place) {
        (choices.pivot, choices.pivot_place) = (PivotAt::Picked, place);
        self.show_transform(choices);
        let [x, y, z] = place;
        self.status_message = format!("{NAME}: pivot at {x:.3} {y:.3} {z:.3} mm");
    }
}

#[cfg(test)]
mod tests;
