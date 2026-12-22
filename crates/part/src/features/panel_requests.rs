// SPDX-License-Identifier: GPL-2.0-only
//! Make a feature from the values of its property panel.
use super::{
    PartFeatureKind, PartFeatureSlice, chamfer, circular_pattern, combine, delete_body,
    delete_face, direct_edit, draft, extrude, fillet, hole, loft, mirror, move_body,
    panel_input::{PanelInput, PanelRequestFn},
    rectangular_pattern, replace_face, revolve, sculpt, shell,
    spec::InitialPanelValues,
    spec_for, split, surfacing_slices, sweep, thicken_offset,
    wire_helpers::wire_err,
    work_axis, work_plane, work_point,
};
use crate::{document::PartDocument, eval::PartEvaluationService, feature::FeatureId};
use oblikovati_foundation::DomainError;
use serde_json::Value;

impl PartFeatureSlice {
    /// Tell if [`Self::create_from_panel`] is available for this slice.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
    /// assert!(PartFeatureSlice::new(PartFeatureKind::Shell).has_panel_request());
    /// ```
    pub fn has_panel_request(&self) -> bool {
        panel_request_fn(self.kind()).is_some()
    }

    /// Make the feature that the values of its panel describe.
    ///
    /// The values go through the same contract arguments as an API call. A slice
    /// without a panel request refuses.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let slice = PartFeatureSlice::new(PartFeatureKind::Extrude);
    /// let made = slice.create_from_panel(&mut doc, &mut eval, &Default::default());
    /// assert!(made.is_err(), "the part has no sketch");
    /// ```
    pub fn create_from_panel(
        &self,
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        values: &InitialPanelValues,
    ) -> Result<String, DomainError> {
        let spec = spec_for(self.kind());
        let make = panel_request_fn(self.kind());
        let make =
            make.ok_or_else(|| wire_err(spec.meta.command_id, "a tool with a panel request"))?;
        let part = eval.evaluate(doc)?;
        let input = PanelInput::new(doc, &part, spec, values);
        let request = input.request(make)?;
        let reply = Self::dispatch_wire(doc, eval, request.method, &request.body.to_string())?;
        require_healthy(doc, eval, &reply, spec.meta.command_id)?;
        Ok(reply)
    }
}

/// A panel stays open with the reason when the kernel cannot make the feature.
fn require_healthy(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    reply: &str,
    command: &str,
) -> Result<(), DomainError> {
    let reply: Value = serde_json::from_str(reply).map_err(|cause| wire_err(command, cause))?;
    if reply["healthy"] != false {
        return Ok(());
    }
    if let Some(reason) = reply["reason"].as_str() {
        return Err(wire_err(command, reason));
    }
    // The reply for a work plane has no reason.
    let plane = FeatureId(reply["index"].as_u64().unwrap_or_default());
    let part = eval.evaluate(doc)?;
    let cause = part.feature_health_summary(plane);
    match cause.is_empty() {
        true => Err(wire_err(command, "a feature that has geometry")),
        false => Err(wire_err(command, cause)),
    }
}

fn panel_request_fn(kind: PartFeatureKind) -> Option<PanelRequestFn> {
    Some(match kind {
        PartFeatureKind::Extrude => extrude::panel_request,
        PartFeatureKind::Revolve => revolve::panel_request,
        PartFeatureKind::Sweep => sweep::panel_request,
        PartFeatureKind::Fillet => fillet::panel_request,
        PartFeatureKind::Chamfer => chamfer::panel_request,
        PartFeatureKind::Hole => hole::panel_request,
        PartFeatureKind::Draft => draft::panel_request,
        PartFeatureKind::Split => split::panel_request,
        PartFeatureKind::Shell => shell::panel_request,
        PartFeatureKind::ThickenOffset => thicken_offset::panel_request,
        PartFeatureKind::Combine => combine::panel_request,
        PartFeatureKind::DeleteFace => delete_face::panel_request,
        PartFeatureKind::ReplaceFace => replace_face::panel_request,
        PartFeatureKind::MoveBody => move_body::panel_request,
        PartFeatureKind::DeleteBody => delete_body::panel_request,
        PartFeatureKind::RectangularPattern => rectangular_pattern::panel_request,
        PartFeatureKind::CircularPattern => circular_pattern::panel_request,
        PartFeatureKind::DirectEdit => direct_edit::panel_request,
        PartFeatureKind::Sculpt => sculpt::panel_request,
        PartFeatureKind::Mirror => mirror::panel_request,
        PartFeatureKind::Loft => loft::panel_request,
        _ => {
            return work_plane::panel_request(kind)
                .or_else(|| work_axis::panel_request(kind))
                .or_else(|| work_point::panel_request(kind))
                .or_else(|| surfacing_slices::panel_request(kind));
        }
    })
}
