// SPDX-License-Identifier: GPL-2.0-only
//! Construction Vector: a work axis from one place toward another one, which a tool takes as its
//! direction (#4405). The contract has no length for a work axis, thus only its direction stays.

use super::{
    construction_tools::{SHOW_NAME, names::Naming, one_section},
    object_pivot::{in_part, length_field, reset_button, toggle},
};
use crate::runtime::{
    DesktopRuntime, shell_actions::requests::WireRequest, view_tools::TypedNumbers,
};
use oblikovati_api::{
    types::WORK_AXIS_LINE,
    wire::{CreateWorkAxisArgs, METHOD_WORK_AXES_CREATE},
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.ConstructionVector";
const NAME: &str = "Construction Vector";
const PROMPT: [&str; 2] = [
    "Enter start vector position (X Y Z) (ABS):",
    "Enter end vector position (X Y Z) (ABS):",
];
const FIELDS: [&str; 6] = ["Start X", "Start Y", "Start Z", "End X", "End Y", "End Z"];
const RESET: &str = "Reset";
const NO_LENGTH: &str = "vector has zero length";
/// A shorter vector in cm has no certain direction.
const SHORTEST_CM: f64 = 1e-7; // tol:weld
const MM_IN_CM: f64 = 10.0;

/// The running tool, and the fields of its panel.
pub(in crate::runtime) struct ConstructionVector {
    document: Option<DocumentId>,
    /// The expressions for the start, and then for the end.
    places: [String; 6],
    /// The start in mm that the user typed as a line.
    start: Option<[f64; 3]>,
    /// The fields have an entry that did not make a vector yet.
    is_typed: bool,
    shows_name: bool,
}

impl Default for ConstructionVector {
    fn default() -> Self {
        Self {
            document: None,
            places: FIELDS.map(|_| "0 mm".into()),
            start: None,
            is_typed: false,
            shows_name: false,
        }
    }
}

impl ConstructionVector {
    pub(in crate::runtime) fn stop(&mut self) {
        *self = Self::default();
    }

    pub(in crate::runtime) fn is_running(&self) -> bool {
        self.document.is_some()
    }

    pub(in crate::runtime) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        self.document.and_then(|_| TypedNumbers::read(line))
    }

    /// Only a vector with its name in the view gets a name of its own.
    fn naming(&self) -> Naming<'static> {
        Naming {
            prefix: self.shows_name.then_some("vec"),
            is_shown: self.shows_name,
        }
    }

    /// Take one edit of the panel; `false` for a field that is not in it.
    fn edit(&mut self, name: &str, value: &PanelValue) -> bool {
        let field = FIELDS.iter().position(|field| *field == name);
        match (field, value) {
            (Some(field), PanelValue::Expression(text)) => {
                self.places[field].clone_from(text);
                self.is_typed = true;
            }
            (_, PanelValue::Toggle(is_on)) if name == SHOW_NAME => self.shows_name = *is_on,
            _ if name == RESET => {
                let document = self.document;
                *self = Self {
                    document,
                    ..Self::default()
                };
            }
            _ => return false,
        }
        true
    }

    fn panel(&self) -> PropertyPanelSpec {
        let title = format!("{NAME} Options");
        let fields = FIELDS.iter().zip(&self.places);
        let fields = fields.map(|(name, text)| length_field(name, text));
        let end = [toggle(SHOW_NAME, self.shows_name), reset_button()];
        one_section([COMMAND, "vector"], title, fields.chain(end).collect())
    }
}

/// The place in cm of a typed line. A relative one is a step from the start in mm.
pub(super) fn typed_place(
    typed: &TypedNumbers,
    start: Option<[f64; 3]>,
) -> Result<[f64; 3], String> {
    let &[x, y, z] = typed.numbers() else {
        return Err(format!("{:?}: expected x, y and z in mm", typed.numbers()));
    };
    let place = [x, y, z].map(|mm| mm / MM_IN_CM);
    match typed.is_relative() {
        true => Ok(Vec3::add(start.unwrap_or_default(), place)),
        false => Ok(place),
    }
}

fn axis_args(origin: [f64; 3], direction: [f64; 3]) -> CreateWorkAxisArgs {
    CreateWorkAxisArgs {
        kind: WORK_AXIS_LINE.0.into(),
        origin: Some(origin.to_vec()),
        direction: Some(direction.to_vec()),
        ..Default::default()
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run the command of this module; `false` when `command` is another command, or when the
    /// front document is no part.
    pub(in crate::runtime) fn try_construction_vector_command(&mut self, command: &str) -> bool {
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let part = part.map(|document| document.id());
        if command != COMMAND || part.is_none() {
            return false;
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.construction_vector = ConstructionVector {
            document: part,
            ..ConstructionVector::default()
        };
        self.status_message = format!("{NAME}: {}", PROMPT[0]);
        let panel = self.frame.construction_vector.panel();
        self.shell.open_property_panel(panel);
        true
    }

    pub(in crate::runtime) fn vector_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        self.frame.construction_vector.is_running()
            && spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_vector_panel(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let is_known =
            self.vector_panel_is_open() && self.frame.construction_vector.edit(field, value);
        if is_known {
            let panel = self.frame.construction_vector.panel();
            self.shell.update_property_panel(panel);
        }
        is_known
    }

    /// OK also ends the tool. A refusal keeps the panel open.
    pub(in crate::runtime) fn commit_vector_panel(&mut self, keep_open: bool) -> bool {
        if !self.vector_panel_is_open() {
            return false;
        }
        match self.make_vector_of_panel() {
            Err(reason) => self.status_message = reason,
            Ok(()) if keep_open => {}
            Ok(()) => {
                self.shell.close_property_panel();
                self.frame.construction_vector.stop();
            }
        }
        true
    }

    /// Typed lines made their vector before OK, thus OK then only closes the panel.
    fn make_vector_of_panel(&mut self) -> Result<(), String> {
        if !self.frame.construction_vector.is_typed {
            return Ok(());
        }
        let mut places = [0.0; 6];
        for (place, text) in places
            .iter_mut()
            .zip(self.frame.construction_vector.places.clone())
        {
            *place = self.length_cm(&text)?;
        }
        let [a, b, c, d, e, f] = places;
        self.make_vector([a, b, c], [d, e, f])
    }

    pub(in crate::runtime) fn end_construction_vector(&mut self) -> bool {
        let runs = self.frame.construction_vector.is_running();
        if runs {
            self.frame.construction_vector.stop();
            self.status_message = "Ready".into();
        }
        runs
    }

    /// The first line is the start, and the second line is the end. Then the next vector starts.
    pub(in crate::runtime) fn type_in_vector_tool(
        &mut self,
        typed: &TypedNumbers,
    ) -> Result<(), String> {
        let start = self.frame.construction_vector.start;
        let place = typed_place(typed, start)?;
        let Some(start) = start else {
            self.frame.construction_vector.start = Some(place);
            self.status_message = format!("{NAME}: {}", PROMPT[1]);
            return Ok(());
        };
        self.make_vector(start, place)
    }

    /// The places are in cm along the axes of the construction plane.
    fn make_vector(&mut self, start: [f64; 3], end: [f64; 3]) -> Result<(), String> {
        let plane = self.working_plane();
        let [start, end] = [start, end].map(|place| in_part(place, plane.as_ref()));
        let along = Vec3::sub(end, start);
        let length = Vec3::dot(along, along).sqrt();
        if length < SHORTEST_CM {
            return Err(NO_LENGTH.into());
        }
        let args = axis_args(start, along.map(|part| part / length));
        let naming = self.frame.construction_vector.naming();
        let request = WireRequest::new(METHOD_WORK_AXES_CREATE, &args)?;
        self.create_named(NAME, &request, &naming)?;
        self.frame.construction_vector.start = None;
        self.frame.construction_vector.is_typed = false;
        self.status_message = format!("{NAME}: {:.3} mm", length * MM_IN_CM);
        Ok(())
    }
}

#[cfg(test)]
#[path = "construction_vector_tests.rs"]
mod tests;
