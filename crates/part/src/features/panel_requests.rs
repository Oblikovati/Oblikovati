// SPDX-License-Identifier: GPL-2.0-only
//! Make a feature from the values of its property panel.
use super::{
    PartFeatureSlice, body_name, linked_args::SizeLinks, panel_input::PanelInput, sized_datum,
    spec::InitialPanelValues, spec_for, ucs::own_items, wire, wire_helpers::wire_err,
    wire_index::WorkList,
};
use crate::{document::PartDocument, eval::PartEvaluationService, feature::FeatureId};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_foundation::DomainError;
use serde_json::Value;

impl PartFeatureSlice {
    /// Make the feature that the values of its panel describe.
    ///
    /// The values go through the same contract arguments as an API call.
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
        let values = own_items(doc, values)?;
        self.make_from_panel(doc, eval, &values, SizeLinks::Make)
    }

    /// The reason why the values of this panel describe no feature, for example two curves that are
    /// not a boundary. A feature that the kernel then cannot make is not refused here: the user
    /// gets the report of that failure after OK.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let mut eval = PartEvaluationService::new();
    /// let slice = PartFeatureSlice::new(PartFeatureKind::Extrude);
    /// let refusal = slice.panel_refusal(&mut doc, &mut eval, &Default::default());
    /// assert!(refusal.is_some(), "no profile is selected");
    /// ```
    pub fn panel_refusal(
        &self,
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        values: &InitialPanelValues,
    ) -> Option<DomainError> {
        let spec = spec_for(self.kind());
        let values = match own_items(doc, values) {
            Ok(values) => values,
            Err(cause) => return Some(cause),
        };
        let part = eval.evaluate(doc).ok()?;
        let input = PanelInput::new(doc, &part, spec, &values);
        input.request(spec.panel_request).err()
    }

    /// As [`Self::create_from_panel`]; `links` tells if the sizes become parameters.
    pub(super) fn make_from_panel(
        &self,
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        values: &InitialPanelValues,
        links: SizeLinks,
    ) -> Result<String, DomainError> {
        let spec = spec_for(self.kind());
        let part = eval.evaluate(doc)?;
        let input = PanelInput::new(doc, &part, spec, values);
        let request = input.request(spec.panel_request)?;
        let reply = match request.method {
            METHOD_FEATURES_ADD => wire::add_feature(doc, eval, &request.body.to_string(), links)?,
            method => sized_datum::create_from_panel(doc, eval, (method, &request.body), links)?,
        };
        require_healthy(doc, eval, &reply, spec.meta.command_id)?;
        name_new_body(doc, eval, (&reply, spec.meta.command_id), values)?;
        Ok(reply)
    }
}

fn name_new_body(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (reply, command): (&str, &str),
    values: &InitialPanelValues,
) -> Result<(), DomainError> {
    let reply: Value = serde_json::from_str(reply).map_err(|cause| wire_err(command, cause))?;
    let Some(id) = reply["id"].as_u64() else {
        // A work plane has no body.
        return Ok(());
    };
    body_name::store(doc, eval, (command, FeatureId(id)), values).map(|_| ())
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
    require_plane_health(doc, eval, reply["index"].as_i64().unwrap_or(-1), command)
}

fn require_plane_health(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    index: i64,
    command: &str,
) -> Result<(), DomainError> {
    let plane = WorkList::Planes.feature_at(doc, index)?;
    let cause = eval.evaluate(doc)?.feature_health_summary(plane);
    match cause.is_empty() {
        true => Err(wire_err(command, "a feature that has geometry")),
        false => Err(wire_err(command, cause)),
    }
}
