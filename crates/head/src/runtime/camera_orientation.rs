// SPDX-License-Identifier: GPL-2.0-only
//! Geometric Orientation: a click turns the normal of a surface toward the camera (#4405).

use super::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{
    FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM, FaceEvaluateArgs, FaceEvaluateResult,
    METHOD_BODY_FACE_EVALUATE, METHOD_FEATURES_ADD, ViewportPickedEvent,
    featureargs::KIND_REVERSE_SURFACE_UV,
};
use oblikovati_command_core::SelectorKind;
use oblikovati_workspace::DocumentFiles;
use serde_json::json;

const NAME: &str = "Geometric Orientation";
const AMBIGUOUS: &str = "orientation ambiguous at pick, pick elsewhere";
/// The least part of the normal along the view line that tells a side.
const LEAST_FACING: f64 = 0.01;

/// Whether `normal` points away from the eye; `None` when the user sees the surface edge-on.
fn points_away(normal: [f64; 3], view: [f64; 3]) -> Option<bool> {
    let dot = |a: [f64; 3], b: [f64; 3]| -> f64 { a.iter().zip(b).map(|(a, b)| a * b).sum() };
    let facing = dot(normal, view) / dot(view, view).sqrt();
    (facing.abs() >= LEAST_FACING).then_some(facing > 0.0)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Turn the surface at the cursor. The feature that reverses U keeps the shape and the trims,
    /// and it runs again after each change of the surface.
    pub(super) fn orient_surface_at(&mut self, position: [i32; 2]) -> Result<(), String> {
        let Some(hit) = self.pick_surface_at(position)? else {
            // The view line does not cross a surface that is parallel to it, only its edge.
            let edge = self.item_at(SelectorKind::Edge, position)?;
            let reason = edge.map_or("Select a surface", |_| AMBIGUOUS);
            return Err(format!("{NAME}: {reason}"));
        };
        let normal = self.parameter_normal(&hit)?;
        let (ray, _) = self.view_line_at(position)?;
        let is_away = points_away(normal, ray.direction);
        let is_away = is_away.ok_or_else(|| format!("{NAME}: {AMBIGUOUS}"))?;
        if is_away {
            self.reverse_surface(&hit.body_key)?;
        }
        let done = if is_away { "is now" } else { "is already" };
        self.status_message = format!("{NAME}: the normal {done} toward the camera");
        Ok(())
    }

    fn reverse_surface(&mut self, body: &str) -> Result<(), String> {
        let args = json!({ "target": { "bodyKey": body }, "operation": "reverseU" });
        let request = json!({ "kind": KIND_REVERSE_SURFACE_UV, "args": args });
        self.run_request(&WireRequest::new(METHOD_FEATURES_ADD, &request)?)
    }

    /// The direction of dU x dV at the picked point.
    fn parameter_normal(&mut self, hit: &ViewportPickedEvent) -> Result<[f64; 3], String> {
        let face = [hit.body_key.as_str(), &hit.face_key];
        let nearest = self.evaluate_face(face, FACE_EVAL_CLOSEST_POINT, hit.point.to_vec())?;
        let place = nearest.u_vs.unwrap_or_default();
        let normals = self.evaluate_face(face, FACE_EVAL_NORMAL_AT_PARAM, place)?;
        let normals = normals.normals.unwrap_or_default();
        let count = normals.len();
        let normal = normals.try_into();
        normal.map_err(|_| format!("{NAME}: expected a normal with 3 numbers, got {count}"))
    }

    /// Read a face by the keys of its body and of itself.
    pub(super) fn evaluate_face(
        &mut self,
        [body, face]: [&str; 2],
        mode: &str,
        inputs: Vec<f64>,
    ) -> Result<FaceEvaluateResult, String> {
        let args = FaceEvaluateArgs {
            body_key: body.to_owned(),
            face_key: face.to_owned(),
            mode: mode.to_owned(),
            inputs: Some(inputs),
            ..Default::default()
        };
        let reply = self.request_reply(&WireRequest::new(METHOD_BODY_FACE_EVALUATE, &args)?)?;
        serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_BODY_FACE_EVALUATE} reply: {cause}"))
    }
}

#[cfg(test)]
#[path = "camera_orientation_tests.rs"]
mod tests;
