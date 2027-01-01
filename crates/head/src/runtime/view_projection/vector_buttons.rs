// SPDX-License-Identifier: GPL-2.0-only
//! The buttons of Project that need the camera, the scene or the history: Retain Vector, Create
//! Vector and Undo. The status shows the vector of the view (#4405).
use super::DIRECTION;
use crate::runtime::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::{
    types::WORK_AXIS_LINE,
    wire::{CreateWorkAxisArgs, METHOD_WORK_AXES_CREATE},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.ProjectCos";
const OPTION: &str = "vectorOptions";
const VIEW: &str = "View";
/// The fields that give the vector.
const VECTOR_FIELDS: [&str; 3] = [OPTION, DIRECTION, "vector"];

/// The vector that the next starts of Project have: each field with its value.
#[derive(Default)]
pub(in crate::runtime) struct RetainedVector(Vec<(&'static str, PanelValue)>);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Do what the button `field` of Project tells. Each other field does nothing.
    pub(in crate::runtime) fn press_vector_button(&mut self, field: &str) {
        if !self.is_projecting() {
            return;
        }
        let done = match field {
            "retainVector" => {
                self.retain_vector();
                Ok("Project: the vector stays for the next projections".into())
            }
            "createVector" => self.create_vector(),
            "undoProjection" => self.undo_projection(),
            _ => return self.show_view_vector(),
        };
        self.status_message = done.unwrap_or_else(|cause| format!("Project: {cause}"));
    }

    fn is_projecting(&self) -> bool {
        let tool = self.workspace.repl().active_tool();
        tool.is_some_and(|tool| tool.command_id() == COMMAND)
    }

    fn vector_field(&self, field: &str) -> Option<PanelValue> {
        let tool = self.workspace.repl().active_tool()?;
        tool.commit_values().get(field).cloned()
    }

    fn retain_vector(&mut self) {
        let fields = VECTOR_FIELDS.into_iter();
        let kept = fields.filter_map(|field| Some((field, self.vector_field(field)?)));
        self.frame.retained_vector = RetainedVector(kept.collect());
    }

    pub(super) fn use_retained_vector(&mut self) {
        if self.is_projecting() {
            for (field, value) in self.frame.retained_vector.0.clone() {
                self.workspace.edit_active_tool_field(field, value);
            }
        }
    }

    /// From the eye into the scene, or along the chosen axis.
    fn unit_vector(&self) -> Result<[f64; 3], String> {
        let option = match self.vector_field(OPTION) {
            Some(PanelValue::Choice(option)) => option,
            _ => VIEW.into(),
        };
        match option.as_str() {
            "X" => Ok([1.0, 0.0, 0.0]),
            "Y" => Ok([0.0, 1.0, 0.0]),
            "Z" => Ok([0.0, 0.0, 1.0]),
            VIEW => self.view_vector().ok_or("the view has no direction".into()),
            _ => Err(format!("{option:?}: expected X, Y, Z or {VIEW}")),
        }
    }

    fn view_vector(&self) -> Option<[f64; 3]> {
        let Some(PanelValue::Text(text)) = self.vector_field(DIRECTION) else {
            return None;
        };
        let parts: Vec<f64> = text
            .split(',')
            .map_while(|part| part.parse().ok())
            .collect();
        let to_eye: [f64; 3] = parts.try_into().ok()?;
        let length = Vec3::dot(to_eye, to_eye).sqrt();
        (length > 0.0).then(|| to_eye.map(|part| -part / length))
    }

    fn create_vector(&mut self) -> Result<String, String> {
        let args = CreateWorkAxisArgs {
            kind: WORK_AXIS_LINE.0.into(),
            origin: Some(self.workspace.camera().target.to_vec()),
            direction: Some(self.unit_vector()?.to_vec()),
            ..Default::default()
        };
        let request = WireRequest::new(METHOD_WORK_AXES_CREATE, &args)?;
        self.in_one_step("Create Vector", |rt| rt.request_reply(&request).map(drop))?;
        self.sync_display_from_workspace()?;
        Ok("Project: the vector is in the scene".into())
    }

    /// Only the last projection: each other step stays.
    fn undo_projection(&mut self) -> Result<String, String> {
        let part = self.workspace.active_document();
        let part = part.and_then(|document| document.as_part());
        if !part.is_some_and(|part| part.document().ends_with_projection()) {
            return Err("the last step is no projection".into());
        }
        self.start_command("Edit.Undo")?;
        Ok("Project: the last projection is undone".into())
    }

    /// The prompt has the vector only while the view gives it.
    fn show_view_vector(&mut self) {
        let is_view = self.unit_vector().ok() == self.view_vector();
        let tool = self.workspace.repl().active_tool();
        if let (Some(tool), Some([x, y, z]), true) = (tool, self.view_vector(), is_view) {
            let prompt = tool.prompt();
            self.status_message = format!("{prompt} Vector: ({x:.3} {y:.3} {z:.3})");
        }
    }
}

#[cfg(test)]
#[path = "vector_buttons_tests.rs"]
mod tests;
