// SPDX-License-Identifier: GPL-2.0-only
//! Thicken: give the selected freeform body a thickness (#4405).
use super::{
    flatten::{controls, is_on, shown_choice},
    parse_freeform_ref_id,
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{WORK_REF_X_AXIS, WORK_REF_Y_AXIS, WORK_REF_Z_AXIS},
    wire::METHOD_FEATURES_ADD,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::Vec3;
use oblikovati_workspace::DocumentFiles;
use serde_json::json;

/// Panel text and argument value of the types of the border.
const TYPES: [(&str, &str); 3] = [("Sharp", "sharp"), ("Soft", "soft"), ("No Edge", "noEdge")];

const ORIGIN_AXES: [(&str, [f64; 3]); 3] = [
    (WORK_REF_X_AXIS, [1.0, 0.0, 0.0]),
    (WORK_REF_Y_AXIS, [0.0, 1.0, 0.0]),
    (WORK_REF_Z_AXIS, [0.0, 0.0, 1.0]),
];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn commit_freeform_thicken(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let mut refs = self.frame.pending_freeform_refs.iter();
        let id = refs.find_map(|item| parse_freeform_ref_id(item));
        let id = id.ok_or("Freeform.Thicken: select a freeform body")?;
        let thickness = shown_text(spec, "thickness").unwrap_or_default();
        let args = json!({
            "body": format!("#{id}"),
            "type": border_name(spec)?,
            "thickness": thickness,
            "axis": self.picked_axis_direction(spec)?,
            "flip": is_on(spec, "flip"),
        });
        let request = json!({ "kind": "freeformThicken", "args": args });
        self.change_form(METHOD_FEATURES_ADD, &request)?;
        Ok(format!("Thickened freeform feature {id} by {thickness}"))
    }

    /// No axis for the direction Normal.
    fn picked_axis_direction(
        &mut self,
        spec: &PropertyPanelSpec,
    ) -> Result<Option<[f64; 3]>, String> {
        if shown_choice(spec, "direction") != Some("Axis") {
            return Ok(None);
        }
        let mut refs = self.frame.pending_freeform_refs.iter();
        let axis = refs.find(|item| parse_freeform_ref_id(item).is_none());
        let axis = axis.ok_or("Freeform.Thicken: select an axis")?.clone();
        if let Some((_, direction)) = ORIGIN_AXES.iter().find(|(name, _)| *name == axis) {
            return Ok(Some(*direction));
        }
        let datums = self.workspace.shown_datums();
        let datums = datums.map_err(|cause| cause.to_string())?;
        let line = datums.into_iter().find(|(name, _)| *name == axis);
        let direction = line.and_then(|(_, line)| Some(Vec3::sub(*line.last()?, *line.first()?)));
        let refuse = || format!("Freeform.Thicken: {axis:?}, expected an axis");
        direction.map(Some).ok_or_else(refuse)
    }
}

fn border_name(spec: &PropertyPanelSpec) -> Result<&'static str, String> {
    let chosen = shown_choice(spec, "type").unwrap_or_default();
    let border = TYPES.iter().find(|(label, _)| *label == chosen);
    let border = border.map(|(_, name)| *name);
    border.ok_or_else(|| format!("Freeform.Thicken: type {chosen:?}, expected one of {TYPES:?}"))
}

pub(super) fn shown_text<'a>(spec: &'a PropertyPanelSpec, field: &str) -> Option<&'a str> {
    controls(spec).find_map(|control| match control {
        PanelControlSpec::TextInput { id, value, .. } if id == field => Some(value.as_str()),
        _ => None,
    })
}
