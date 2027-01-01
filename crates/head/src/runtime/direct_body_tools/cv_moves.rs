// SPDX-License-Identifier: GPL-2.0-only
//! Move CV and Move CV Normal: they move the control vertices (CVs) that a selection tool picked.
//! Each surface gets one CV Sculpt feature, thus its history stays (#4405).

mod drag;

use crate::runtime::{
    DesktopRuntime, shell_actions::requests::WireRequest, view_tools::TypedNumbers,
};
use oblikovati_api::wire::{
    BodyInfo, FeatureInfo, METHOD_FEATURES_ADD, featureargs::KIND_CV_SCULPT,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::Dimension;
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
struct CvMoveTool {
    command: &'static str,
    name: &'static str,
    /// The frame of the steps in the request.
    frame: &'static str,
    prompt: &'static str,
    /// The place in the request of each typed number.
    order: [usize; 3],
    /// The panel has the steps; else the pointer and the typed numbers give them.
    has_steps: bool,
}

const TOOLS: [CvMoveTool; 2] = [
    CvMoveTool {
        command: "Surface.MoveCv",
        name: "Move CV",
        frame: "world",
        prompt: "Enter the steps (x, y, z)",
        order: [0, 1, 2],
        has_steps: true,
    },
    // The user types the step along the normal first, and the request has it last.
    CvMoveTool {
        command: "Surface.MoveCvNormal",
        name: "Move CV Normal",
        frame: "uvn",
        prompt: "Enter the steps (n, u, v)",
        order: [2, 0, 1],
        has_steps: false,
    },
];
const AXES: [&str; 3] = ["X", "Y", "Z"];
const SENSITIVITY: &str = "Mouse sensitivity";
/// The usual step in mm for each pixel of a drag.
const USUAL_SENSITIVITY: &str = "0.0250";
const RESET: &str = "Reset";
const NO_STEP: &str = "0 mm";
pub(super) const REFERENCE: &str = "a reference cannot change here; edit its source document";

/// The steps along the three directions of the frame, as expressions.
pub(super) type Steps = [String; 3];
/// The picked row and column of the CVs of each face.
type PickedCvs = BTreeMap<String, Vec<[u32; 2]>>;

/// The old and the new start of the items of each face.
type Renames = Vec<(String, String)>;

/// The running tool, and the steps in its panel.
#[derive(Default)]
pub(in crate::runtime) struct CvMoves {
    tool: Option<&'static CvMoveTool>,
    steps: Steps,
    sensitivity: String,
    held: Option<drag::Held>,
}

impl CvMoves {
    fn of(tool: &'static CvMoveTool) -> Self {
        Self {
            tool: Some(tool),
            steps: no_steps(),
            sensitivity: USUAL_SENSITIVITY.into(),
            held: None,
        }
    }

    pub(in crate::runtime) fn stop(&mut self) {
        *self = Self::default();
    }

    pub(in crate::runtime) fn is_running(&self) -> bool {
        self.tool.is_some()
    }

    /// The numbers of a line; `None` when no tool runs or when the line is a command.
    pub(in crate::runtime) fn typed(&self, line: &str) -> Option<TypedNumbers> {
        self.tool.and_then(|_| TypedNumbers::read(line))
    }

    fn fields(&self, tool: &CvMoveTool) -> Vec<PanelControlSpec> {
        if !tool.has_steps {
            return vec![field(SENSITIVITY, Dimension::Unitless, &self.sensitivity)];
        }
        let steps = AXES.iter().zip(&self.steps);
        let steps = steps.map(|(axis, step)| field(axis, Dimension::Length, step));
        steps.collect()
    }

    /// Take one edit of the panel; `false` for a field that is not in it.
    fn edit(&mut self, name: &str, value: &PanelValue) -> bool {
        let axis = AXES.iter().position(|axis| *axis == name);
        match (axis, value) {
            (Some(axis), PanelValue::Expression(step)) => self.steps[axis].clone_from(step),
            (None, PanelValue::Expression(text)) if name == SENSITIVITY => {
                self.sensitivity.clone_from(text);
            }
            _ if name == RESET => {
                self.steps = no_steps();
                self.sensitivity = USUAL_SENSITIVITY.into();
            }
            _ => return false,
        }
        true
    }

    fn panel(&self, tool: &CvMoveTool) -> PropertyPanelSpec {
        let reset = PanelControlSpec::Button {
            id: RESET.into(),
            label: RESET.into(),
            enabled: true,
        };
        let title = format!("{} Options", tool.name);
        let mut panel = PropertyPanelSpec::new(tool.command, title.clone());
        panel.sections = vec![PanelSection {
            id: "steps".into(),
            title,
            collapsed: false,
            controls: self.fields(tool).into_iter().chain([reset]).collect(),
        }];
        panel
    }
}

fn field(name: &str, dimension: Dimension, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: name.into(),
        label: name.into(),
        dimension,
        expression: expression.into(),
        parameter_menu: false,
    }
}

fn no_steps() -> Steps {
    AXES.map(|_| NO_STEP.into())
}

/// The key of the face of a CV, and its row and column; `None` for another item.
pub(super) fn cv_parts(item: &str) -> Option<(&str, [u32; 2])> {
    let words: Vec<&str> = item.split(':').collect();
    let ["cv", _, face, row, column] = words.as_slice() else {
        return None;
    };
    Some((*face, [row.parse().ok()?, column.parse().ok()?]))
}

/// The CVs in the selection. Other items do not count.
fn picked_cvs(items: &[String]) -> PickedCvs {
    let mut picked = PickedCvs::new();
    for (face, cell) in items.iter().filter_map(|item| cv_parts(item)) {
        picked.entry(face.to_owned()).or_default().push(cell);
    }
    picked
}

/// The item of a CV and its step. A CV that only follows is not in the selection.
pub(super) struct CvStep {
    pub(super) item: String,
    pub(super) by: Steps,
    pub(super) is_picked: bool,
}

/// The first face in the sequence of the keys, thus the features are always in one sequence.
fn first_face(steps: &[CvStep]) -> Option<String> {
    let faces = steps
        .iter()
        .filter_map(|step| Some(cv_parts(&step.item)?.0));
    faces.min().map(str::to_owned)
}

fn is_on(item: &str, face: &str) -> bool {
    item.split(':').nth(2) == Some(face)
}

fn faces(body: &BodyInfo) -> &[String] {
    body.face_keys.as_deref().unwrap_or_default()
}

/// The start of the item of each CV, for each face of `body`.
fn cv_starts(body: &BodyInfo) -> Vec<String> {
    let of_face = |face: &String| format!("cv:{}:{face}:", body.key);
    faces(body).iter().map(of_face).collect()
}

fn rename(steps: &mut [CvStep], renames: &Renames) {
    for CvStep { item, .. } in steps {
        let mut ends = renames.iter();
        let found = ends.find_map(|(old, new)| Some(format!("{new}{}", item.strip_prefix(old)?)));
        if let Some(found) = found {
            *item = found;
        }
    }
}

/// The step for each direction of the request, in mm. A number that is not typed is 0.
fn typed_steps(tool: &CvMoveTool, typed: &TypedNumbers) -> Result<Steps, String> {
    let numbers = typed.numbers();
    if numbers.len() > AXES.len() {
        return Err(format!("{numbers:?}: expected 1 to 3 steps in mm"));
    }
    let mut steps = no_steps();
    for (number, place) in numbers.iter().zip(tool.order) {
        steps[place] = format!("{number} mm");
    }
    Ok(steps)
}

fn sculpt_request(frame: &str, face: &str, steps: &[CvStep]) -> Value {
    let moved = steps.iter().filter_map(|step| {
        let (_, [u, v]) = cv_parts(&step.item)?;
        Some(json!({ "u": u, "v": v, "delta": [0.0, 0.0, 0.0], "deltaExpr": step.by }))
    });
    let moved: Vec<Value> = moved.collect();
    json!({
        "kind": KIND_CV_SCULPT,
        "args": { "targetFaceKey": face, "frame": frame, "deltas": moved },
    })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(in crate::runtime) fn try_cv_move_command(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let Some(tool) = TOOLS.iter().find(|tool| tool.command == command) else {
            return Ok(false);
        };
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        if self.reference_is_picked()? {
            self.status_message = format!("{}: {REFERENCE}", tool.name);
            return Ok(true);
        }
        self.status_message = format!("{}: {}", tool.name, tool.prompt);
        self.frame.cv_moves = CvMoves::of(tool);
        let panel = self.frame.cv_moves.panel(tool);
        self.shell.open_property_panel(panel);
        Ok(true)
    }

    pub(in crate::runtime) fn cv_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let tool = self.frame.cv_moves.tool.zip(spec);
        tool.is_some_and(|(tool, spec)| spec.command_id == tool.command)
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_cv_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        let tool = self.frame.cv_moves.tool;
        let Some(tool) = tool.filter(|_| self.cv_panel_is_open()) else {
            return false;
        };
        let is_known = self.frame.cv_moves.edit(field, value);
        if is_known {
            let panel = self.frame.cv_moves.panel(tool);
            self.shell.update_property_panel(panel);
        }
        is_known
    }

    /// OK also ends the tool. A refusal keeps the panel open.
    pub(in crate::runtime) fn commit_cv_panel(&mut self, keep_open: bool) -> bool {
        let tool = self.frame.cv_moves.tool;
        let Some(tool) = tool.filter(|_| self.cv_panel_is_open()) else {
            return false;
        };
        match self.move_by_panel(tool) {
            Err(reason) => self.status_message = reason,
            Ok(()) if keep_open => {}
            Ok(()) => {
                self.shell.close_property_panel();
                self.frame.cv_moves.stop();
            }
        }
        true
    }

    /// The tool with the pointer made its moves before OK.
    fn move_by_panel(&mut self, tool: &CvMoveTool) -> Result<(), String> {
        let steps = self.frame.cv_moves.steps.clone();
        match tool.has_steps {
            true => self.move_picked_cvs(tool, &steps),
            false => Ok(()),
        }
    }

    /// Move the picked CVs by the typed steps, as one undo step.
    pub(in crate::runtime) fn type_in_cv_tool(
        &mut self,
        typed: &TypedNumbers,
    ) -> Result<(), String> {
        let tool = self.frame.cv_moves.tool;
        let tool = tool.ok_or("expected a running tool, got none")?;
        let steps = typed_steps(tool, typed)?;
        self.move_picked_cvs(tool, &steps)
    }

    /// The moved CVs stay picked, thus the user can move them again.
    fn move_picked_cvs(&mut self, tool: &CvMoveTool, steps: &Steps) -> Result<(), String> {
        let picks = self.selected_model_items().iter();
        let picks = picks.filter(|item| cv_parts(item).is_some());
        let steps = picks.map(|item| CvStep {
            item: item.clone(),
            by: steps.clone(),
            is_picked: true,
        });
        let steps: Vec<_> = steps.collect();
        let count = steps.len();
        if count == 0 {
            return Err(format!("{}: pick CVs first with Pick CV", tool.name));
        }
        self.sculpt_picked(tool.name, tool.frame, steps)?;
        self.status_message = format!("{}: {count} moved", tool.name);
        Ok(())
    }

    /// Move the CVs as one undo step with the name `label`. The picked ones stay picked.
    pub(super) fn sculpt_picked(
        &mut self,
        label: &str,
        frame: &str,
        steps: Vec<CvStep>,
    ) -> Result<(), String> {
        let mut moved = Vec::new();
        self.in_one_step(label, |rt| {
            moved = rt.sculpt_each_face(frame, steps)?;
            Ok(())
        })?;
        let picked = moved.into_iter().filter(|step| step.is_picked);
        self.select_items(picked.map(|step| step.item).collect());
        Ok(())
    }

    /// The moved CVs with their new items. The result of one face gives new keys to the other faces.
    fn sculpt_each_face(
        &mut self,
        frame: &str,
        mut waiting: Vec<CvStep>,
    ) -> Result<Vec<CvStep>, String> {
        let mut moved = Vec::new();
        while let Some(face) = first_face(&waiting) {
            let (mut own, mut others): (Vec<_>, Vec<_>) = waiting
                .into_iter()
                .partition(|step| is_on(&step.item, &face));
            let renames = self.sculpt_face(&sculpt_request(frame, &face, &own), &face)?;
            rename(&mut own, &renames);
            rename(&mut others, &renames);
            moved.extend(own);
            waiting = others;
        }
        Ok(moved)
    }

    /// Add the feature. The result is a new body, and the reply has the old and the new start of
    /// the item of a CV for each of its faces.
    fn sculpt_face(&mut self, request: &Value, face: &str) -> Result<Renames, String> {
        let before = self.shown_bodies()?;
        let before = before
            .iter()
            .find(|body| faces(body).contains(&face.into()));
        let starts = before.map(cv_starts).unwrap_or_default();
        let reply = self.request_reply(&WireRequest::new(METHOD_FEATURES_ADD, request)?)?;
        let made: FeatureInfo =
            serde_json::from_slice(&reply).map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        let after = self.shown_bodies()?;
        let after = after.iter().find(|body| body.feature_id == made.id);
        let ends = after.map(cv_starts).unwrap_or_default();
        Ok(starts.into_iter().zip(ends).collect())
    }

    pub(in crate::runtime) fn end_cv_move(&mut self) -> bool {
        let runs = self.frame.cv_moves.is_running();
        if runs {
            self.frame.cv_moves.stop();
            self.status_message = "Ready".into();
        }
        runs
    }
}

#[cfg(test)]
#[path = "cv_moves_tests.rs"]
mod tests;
