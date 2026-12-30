// SPDX-License-Identifier: GPL-2.0-only
//! Bridge and Mirror: features that make a new cage from the cage of a freeform body (#4405).
use super::{
    flatten::is_on, is_plane_ref, parse_freeform_ref_id, parse_ref_tail_index, thicken::shown_text,
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;
use serde_json::{Value, json};

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_combined_form(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        match spec.command_id.as_str() {
            "Freeform.Mirror" => self.commit_freeform_mirror(spec),
            _ => self.commit_freeform_bridge(spec),
        }
    }

    fn commit_freeform_bridge(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let first = self.picked_side("side1")?;
        let second = self.picked_side("side2")?;
        if first.0 != second.0 {
            return Err(format!(
                "Freeform.Bridge: faces of the features {} and {}, expected one body",
                first.0, second.0
            ));
        }
        let args = json!({
            "body": format!("#{}", first.0),
            "side1": first.1,
            "side2": second.1,
            "faces": shown_count(spec, "faces")?,
            "twists": shown_number(spec, "twists")?,
        });
        let request = json!({ "kind": "freeformBridge", "args": args });
        self.change_form(METHOD_FEATURES_ADD, &request)?;
        Ok(format!("Bridged two sides of freeform feature {}", first.0))
    }

    /// The body and the numbers of the faces that one selection of the panel has.
    fn picked_side(&self, side: &str) -> Result<(u64, Vec<usize>), String> {
        let refs = self.frame.pending_freeform_refs.iter();
        let refs = refs.filter(|item| self.frame.freeform_preview.selector_of(item) == Some(side));
        let face = |item: &String| {
            let place = parse_freeform_ref_id(item).zip(parse_ref_tail_index(item, "/face/"));
            place.ok_or_else(|| format!("Freeform.Bridge: {item:?}, expected a face of a form"))
        };
        let faces = refs.map(face).collect::<Result<Vec<_>, _>>()?;
        let (id, _) = *faces
            .first()
            .ok_or_else(|| format!("Freeform.Bridge: select the faces of {side}"))?;
        if let Some((other, _)) = faces.iter().find(|(owner, _)| *owner != id) {
            return Err(format!(
                "Freeform.Bridge: faces of the features {id} and {other} in {side}, expected one body"
            ));
        }
        Ok((id, faces.into_iter().map(|(_, face)| face).collect()))
    }

    fn commit_freeform_mirror(&mut self, spec: &PropertyPanelSpec) -> Result<String, String> {
        let (id, request) = self.mirror_request(spec)?;
        self.change_form(METHOD_FEATURES_ADD, &request)?;
        // The weld finds no common border when the body crosses the plane or is away from it.
        let is_alone = is_on(spec, "weld") && self.has_faces_of(id)?;
        let note = if is_alone {
            ". The body and its image have no common border, thus they are two bodies"
        } else {
            ""
        };
        Ok(format!("Mirrored freeform feature {id}{note}"))
    }

    /// The selected body and the request that mirrors it.
    fn mirror_request(&self, spec: &PropertyPanelSpec) -> Result<(u64, Value), String> {
        let refs = &self.frame.pending_freeform_refs;
        let id = refs.iter().find_map(|item| parse_freeform_ref_id(item));
        let id = id.ok_or("Freeform.Mirror: select a freeform body")?;
        let plane = refs.iter().find(|item| is_plane_ref(item));
        let plane = plane.ok_or("Freeform.Mirror: select a mirror plane")?;
        let is_welded = is_on(spec, "weld");
        let tolerance = shown_text(spec, "weld_tolerance").filter(|_| is_welded);
        let args = json!({
            "body": format!("#{id}"),
            "plane": plane,
            "weld": is_welded,
            "weldTolerance": tolerance,
        });
        Ok((id, json!({ "kind": "freeformMirror", "args": args })))
    }

    /// Whether the feature still has a body of its own in the model.
    fn has_faces_of(&mut self, feature: u64) -> Result<bool, String> {
        let shown = self.workspace.active_display_snapshot();
        let shown = shown.map_err(|cause| cause.to_string())?;
        let mut faces = shown.iter().flat_map(|shown| &shown.faces);
        Ok(faces.any(|face| face.feature_id.raw() == feature))
    }
}

/// A number of 0 or more without a fraction.
fn shown_count(spec: &PropertyPanelSpec, field: &str) -> Result<u64, String> {
    let text = shown_text(spec, field).unwrap_or_default();
    let refuse = |_| {
        format!(
            "{}: {field} {text:?}, expected a whole number",
            spec.command_id
        )
    };
    text.trim().parse().map_err(refuse)
}

/// A number with a point or with the decimal comma that the panel shows.
fn shown_number(spec: &PropertyPanelSpec, field: &str) -> Result<f64, String> {
    let text = shown_text(spec, field).unwrap_or_default();
    let number = text.trim().replace(',', ".").parse::<f64>().ok();
    let number = number.filter(|number| number.is_finite());
    number.ok_or_else(|| format!("{}: {field} {text:?}, expected a number", spec.command_id))
}

#[cfg(test)]
#[path = "bridge_mirror_tests.rs"]
mod tests;
