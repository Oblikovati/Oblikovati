// SPDX-License-Identifier: GPL-2.0-only
//! Move for surfaces, curves and solids: the user types a place or a step, or drags with one of
//! the three buttons of the mouse (#4405). Each move is one undo step.

mod drag;

use crate::runtime::{
    DesktopRuntime, shell_actions::requests::WireRequest, view_tools::TypedNumbers,
};
use oblikovati_api::wire::{
    BodyInfo, BodyRangeBoxArgs, BodyRangeBoxResult, METHOD_BODY_RANGE_BOX, METHOD_FEATURES_ADD,
    METHOD_OBJECT_TRANSFORMS_GET, ObjectTransformsGetArgs, ObjectTransformsResult,
    featureargs::KIND_MOVE_BODY,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_workspace::DocumentFiles;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

const COMMAND: &str = "Surface.Move";
const NAME: &str = "Move";
const PROMPT: &str = "Enter TRANSLATION (x, y, z) (ABS), or r and a step";
const KIND: &str = "Type";
const GLOBAL: &str = "Global";
const LOCAL: &str = "Local";
const SENSITIVITY: &str = "Mouse sensitivity";
/// The step in mm for a drag of 100 pixels.
pub(super) const SENSITIVITIES: [&str; 4] = ["1", "5", "10", "50"];
const RESET: &str = "Reset";
const HELP: &str = "Transform > Move: type x y z for the place of the selection, or r x y z for a \
                    step in mm. Mouse buttons: drag with the left button along X, with the middle \
                    button along Y, with the right button along Z. Mouse buttons in Local mode: \
                    the same axes, turned with the object.";
const MM_IN_CM: f64 = 10.0;

/// The running tool, and the choices in its panel.
pub(in crate::runtime) struct ObjectMove {
    document: Option<DocumentId>,
    is_local: bool,
    sensitivity: &'static str,
    held: Option<drag::HeldObjects>,
}

impl Default for ObjectMove {
    fn default() -> Self {
        Self {
            document: None,
            is_local: false,
            sensitivity: SENSITIVITIES[0],
            held: None,
        }
    }
}

impl ObjectMove {
    pub(in crate::runtime) fn stop(&mut self) {
        *self = Self::default();
    }

    pub(in crate::runtime) fn is_running(&self) -> bool {
        self.document.is_some()
    }

    /// The numbers of a line; `None` when the tool does not run or when the line is a command.
    pub(in crate::runtime) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        self.document.and_then(|_| TypedNumbers::read(line))
    }

    /// Take one edit of the panel; `false` for a field that is not in it.
    fn edit(&mut self, name: &str, value: &PanelValue) -> bool {
        match (name, value) {
            (KIND, PanelValue::Choice(kind)) => self.is_local = kind == LOCAL,
            (SENSITIVITY, PanelValue::Choice(step)) => {
                let known = SENSITIVITIES.iter().find(|it| *it == step);
                self.sensitivity = known.unwrap_or(&self.sensitivity);
            }
            (RESET, _) => {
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
        let mut panel = PropertyPanelSpec::new(COMMAND, title.clone());
        panel.sections = vec![PanelSection {
            id: "move".into(),
            title,
            collapsed: false,
            controls: self.controls(),
        }];
        panel
    }

    fn controls(&self) -> Vec<PanelControlSpec> {
        let kind = if self.is_local { LOCAL } else { GLOBAL };
        let help = PanelControlSpec::Note {
            id: "help".into(),
            text: HELP.into(),
        };
        let reset = PanelControlSpec::Button {
            id: RESET.into(),
            label: RESET.into(),
            enabled: true,
        };
        vec![
            choice(KIND, &[GLOBAL, LOCAL], kind, true),
            choice(SENSITIVITY, &SENSITIVITIES, self.sensitivity, false),
            help,
            reset,
        ]
    }
}

pub(super) fn choice(
    name: &str,
    options: &[&str],
    selected: &str,
    radio: bool,
) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: name.into(),
        label: name.into(),
        options: options.iter().map(|it| (*it).to_owned()).collect(),
        selected: selected.into(),
        radio,
    }
}

/// X, Y and Z in mm. One number counts for all axes, and a missing one is 0.
pub(super) fn typed_step(numbers: &[f64]) -> Result<[f64; 3], String> {
    match *numbers {
        [all] => Ok([all; 3]),
        [x, y] => Ok([x, y, 0.0]),
        [x, y, z] => Ok([x, y, z]),
        _ => Err(format!("{numbers:?}: expected 1 to 3 numbers in mm")),
    }
}

/// Turn a step about X, then Y, then Z. The angles are in degrees.
fn turned(step: [f64; 3], angles: [f64; 3]) -> [f64; 3] {
    let mut turned = step;
    for (axis, angle) in angles.into_iter().enumerate() {
        let (sin, cos) = angle.to_radians().sin_cos();
        let [from, to] = [(axis + 1) % 3, (axis + 2) % 3];
        let (a, b) = (turned[from], turned[to]);
        turned[from] = a * cos - b * sin;
        turned[to] = a * sin + b * cos;
    }
    turned
}

/// The middle in mm of the box around all boxes.
fn middle_mm(boxes: &[[[f64; 3]; 2]]) -> [f64; 3] {
    std::array::from_fn(|axis| {
        let low = boxes
            .iter()
            .map(|it| it[0][axis])
            .fold(f64::INFINITY, f64::min);
        let high = boxes.iter().map(|it| it[1][axis]);
        let high = high.fold(f64::NEG_INFINITY, f64::max);
        (low + high) / 2.0 * MM_IN_CM
    })
}

fn corner(values: Option<Vec<f64>>) -> Result<[f64; 3], String> {
    let values = values.unwrap_or_default();
    let count = values.len();
    let place = values.try_into();
    place.map_err(|_| format!("{METHOD_BODY_RANGE_BOX}: expected 3 numbers, got {count}"))
}

fn move_request(body: i64, [x, y, z]: [f64; 3]) -> Value {
    let [x, y, z] = [x, y, z].map(|step| format!("{step} mm"));
    let step = json!({ "type": "freeDrag", "x": x, "y": y, "z": z });
    json!({ "kind": KIND_MOVE_BODY, "args": { "bodyIndex": body, "operations": [step] } })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run the command of this module; `false` when `command` is another command, or when the
    /// front document is no part.
    pub(in crate::runtime) fn try_object_move_command(&mut self, command: &str) -> bool {
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let part = part.map(|document| document.id());
        if command != COMMAND || part.is_none() {
            return false;
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.object_move = ObjectMove {
            document: part,
            ..ObjectMove::default()
        };
        self.status_message = format!("{NAME}: {PROMPT}");
        let panel = self.frame.object_move.panel();
        self.shell.open_property_panel(panel);
        true
    }

    pub(in crate::runtime) fn move_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        self.frame.object_move.is_running() && spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_move_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        let is_known = self.move_panel_is_open() && self.frame.object_move.edit(field, value);
        if is_known {
            let panel = self.frame.object_move.panel();
            self.shell.update_property_panel(panel);
        }
        is_known
    }

    /// The typed lines and the drags made the moves before OK.
    pub(in crate::runtime) fn commit_move_panel(&mut self, keep_open: bool) -> bool {
        let is_open = self.move_panel_is_open();
        if is_open && !keep_open {
            self.shell.close_property_panel();
            self.frame.object_move.stop();
        }
        is_open
    }

    pub(in crate::runtime) fn end_object_move(&mut self) -> bool {
        let runs = self.frame.object_move.is_running();
        if runs {
            self.frame.object_move.stop();
            self.status_message = "Ready".into();
        }
        runs
    }

    /// An absolute entry moves the middle of the selection to the typed place. In Local mode the
    /// object is at its own origin, thus both entries are a step.
    pub(in crate::runtime) fn type_in_move_tool(
        &mut self,
        typed: &TypedNumbers,
    ) -> Result<(), String> {
        let place = typed_step(typed.numbers())?;
        if typed.is_relative() || self.frame.object_move.is_local {
            return self.move_selection(place);
        }
        let picked = self.bodies_to_move()?;
        let mut boxes = Vec::with_capacity(picked.len());
        for body in &picked {
            boxes.push(self.box_of(body)?);
        }
        self.move_selection(Vec3::sub(place, middle_mm(&boxes)))
    }

    fn bodies_to_move(&mut self) -> Result<Vec<BodyInfo>, String> {
        let picked = self.picked_bodies()?;
        match picked.is_empty() {
            true => Err(format!("{NAME}: select surfaces, curves or solids first")),
            false => Ok(picked),
        }
    }

    /// The step is in mm, along the axes of the chosen type.
    fn move_selection(&mut self, step: [f64; 3]) -> Result<(), String> {
        let picked = self.bodies_to_move()?;
        let angles = self.angles_of(&picked)?;
        let is_local = self.frame.object_move.is_local;
        self.in_one_step(NAME, |rt| {
            for (body, angles) in picked.iter().zip(angles) {
                let step = if is_local { turned(step, angles) } else { step };
                let request = move_request(body.index, step);
                rt.run_request(&WireRequest::new(METHOD_FEATURES_ADD, &request)?)?;
            }
            Ok(())
        })?;
        let [x, y, z] = step;
        self.status_message = format!("{NAME}: {x:.3} {y:.3} {z:.3} mm");
        Ok(())
    }

    /// The rotation of each body about X, Y and Z in degrees.
    fn angles_of(&mut self, bodies: &[BodyInfo]) -> Result<Vec<[f64; 3]>, String> {
        let keys = bodies.iter().map(|body| body.key.clone()).collect();
        let args = ObjectTransformsGetArgs {
            body_keys: Some(keys),
            ..Default::default()
        };
        let found: ObjectTransformsResult = self.move_reply(METHOD_OBJECT_TRANSFORMS_GET, &args)?;
        let found = found.transforms.unwrap_or_default();
        Ok(found.iter().map(|info| info.rotation_deg).collect())
    }

    fn box_of(&mut self, body: &BodyInfo) -> Result<[[f64; 3]; 2], String> {
        let args = BodyRangeBoxArgs {
            body_index: body.index,
            precise: true,
            ..Default::default()
        };
        let found: BodyRangeBoxResult = self.move_reply(METHOD_BODY_RANGE_BOX, &args)?;
        Ok([corner(found.min)?, corner(found.max)?])
    }

    fn move_reply<T: DeserializeOwned>(
        &mut self,
        method: &'static str,
        args: &impl Serialize,
    ) -> Result<T, String> {
        let reply = self.request_reply(&WireRequest::new(method, args)?)?;
        serde_json::from_slice(&reply).map_err(|cause| format!("{method} reply: {cause}"))
    }
}

#[cfg(test)]
#[path = "object_move_tests.rs"]
mod tests;
