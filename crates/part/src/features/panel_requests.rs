// SPDX-License-Identifier: GPL-2.0-only
//! Make a feature from the values of its property panel.
use super::{
    PartFeatureKind, PartFeatureSlice, body_name,
    linked_args::SizeLinks,
    panel_input::{PanelInput, PanelRequest},
    sized_datum,
    spec::InitialPanelValues,
    spec_for,
    surfacing_slices::{
        achieved, curve_edit, curve_line::refused_line_pick, curve_options, piece_names,
        place_tool, stitch_panels, surface_lines, surface_offset, surface_repair,
    },
    ucs::own_items,
    wire,
    wire_helpers::wire_err,
    wire_index::WorkList,
};
use crate::{
    document::PartDocument,
    document_sketch::{PlacedSketch, SketchPlacement},
    eval::{EvaluatedPart, PartEvaluationService},
    feature::FeatureId,
    locators::ShownLocator,
};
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
        let known = doc.features().features().len();
        let reply = self.make_from_panel(doc, eval, &values, SizeLinks::Make)?;
        let command = spec_for(self.kind()).meta.command_id;
        curve_options::store_pivot(doc, eval, (&reply, command), &values)?;
        place_tool::store_pivot(doc, eval, command, &values)?;
        hide_used_face_sketches(doc, known)?;
        Ok(reply)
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

    /// True when the bodies of a new feature of this kind become the selection after OK.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
    /// assert!(PartFeatureSlice::new(PartFeatureKind::SurfacePrimitive).selects_result());
    /// assert!(!PartFeatureSlice::new(PartFeatureKind::Extrude).selects_result());
    /// ```
    pub fn selects_result(&self) -> bool {
        spec_for(self.kind()).selects_result
    }

    /// Why this tool can never use `item` in `field`; the pick then changes nothing.
    ///
    /// # Example
    /// ```ignore
    /// let why = slice.pick_refusal(&mut doc, &mut eval, "contactCurves", "feature:4");
    /// ```
    pub fn pick_refusal(
        &self,
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        field: &str,
        item: &str,
    ) -> Option<String> {
        if self.kind() == PartFeatureKind::VariableSurfaceOffset {
            return surface_offset::refused_pick(doc, eval, item);
        }
        let spec = spec_for(self.kind());
        let field = surface_lines(self.kind()).iter().find(|it| **it == field)?;
        refused_line_pick((doc, eval), spec, (field, item))
    }

    /// What the user must know of the result of a feature, for its panel. The newest feature is that
    /// of a new panel.
    ///
    /// # Example
    /// ```ignore
    /// let lines = PartFeatureSlice::result_lines(&doc, &evaluated, None); // "Side 1: G2"
    /// ```
    pub fn result_lines(
        doc: &PartDocument,
        evaluated: &EvaluatedPart,
        feature: Option<FeatureId>,
    ) -> Vec<String> {
        let newest = || doc.features().features().last().map(|it| it.id());
        let feature = feature.or_else(newest);
        feature.map_or_else(Vec::new, |id| achieved::result_lines(doc, evaluated, id))
    }

    /// What the view shows beside the result of a previewed mesh tool, in the form of a locator: the
    /// places of the problems, or the colors of the deviation. `feature` is as in
    /// [`Self::result_lines`], and `values` has the switches of the panel.
    ///
    /// # Example
    /// ```ignore
    /// let shown = PartFeatureSlice::result_display(&doc, &evaluated, None, &values);
    /// ```
    pub fn result_display(
        doc: &PartDocument,
        evaluated: &EvaluatedPart,
        feature: Option<FeatureId>,
        values: &InitialPanelValues,
    ) -> Option<ShownLocator> {
        // The source of a large mesh takes time, and most panels show nothing here.
        if !surface_repair::shows_display(values) {
            return None;
        }
        let newest = || doc.features().features().last().map(|it| it.id());
        let id = feature.or_else(newest)?;
        let operation = achieved::measured_mesh(doc, evaluated, id)?;
        surface_repair::result_display(doc, &operation, values)
    }

    /// The demand of the panel that the result of its feature does not obey. The feature is valid, and
    /// the panel shows the text in red. `feature` is as for [`Self::result_lines`].
    ///
    /// # Example
    /// ```ignore
    /// let fault = PartFeatureSlice::result_fault(&doc, None); // "Deviation 4.2 mm, more than ..."
    /// ```
    pub fn result_fault(doc: &PartDocument, feature: Option<FeatureId>) -> Option<String> {
        let newest = || doc.features().features().last().map(|it| it.id());
        achieved::missed_tolerance(doc, feature.or_else(newest)?)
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
        let request = PanelInput::new(doc, &part, spec, values).request(spec.panel_request)?;
        let command = spec.meta.command_id;
        let names = piece_names::for_request(doc, &part, &request)?;
        let known = doc.features().features().len();
        let reply = make_feature(doc, eval, (&request, command), links)?;
        finish_new_body(doc, eval, (&reply, command), values)?;
        let mut others = request.more.iter();
        others.try_for_each(|it| make_feature(doc, eval, (it, command), links).map(|_| ()))?;
        names.map_or(Ok(()), |names| names.give(doc, eval, known))?;
        Ok(reply)
    }
}

fn make_feature(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (request, command): (&PanelRequest, &str),
    links: SizeLinks,
) -> Result<String, DomainError> {
    let reply = match request.method {
        METHOD_FEATURES_ADD => wire::add_feature(doc, eval, &request.body.to_string(), links)?,
        method => sized_datum::create_from_panel(doc, eval, (method, &request.body), links)?,
    };
    require_healthy(doc, eval, &reply, command)?;
    Ok(reply)
}

/// Hide the sketches on a face that the features after the first `known` ones use. Such a sketch
/// stayed over the new body and took the clicks on its faces (#4432). Undo shows it again, and the
/// user can show it in the browser.
fn hide_used_face_sketches(doc: &mut PartDocument, known: usize) -> Result<(), DomainError> {
    let made = doc.features().features().iter().skip(known);
    let made: Vec<FeatureId> = made.map(|feature| feature.id()).collect();
    let is_used = |sketch: &PlacedSketch| {
        let mut users = doc.features().sketch_consumers(sketch.id());
        users.any(|user| made.contains(&user.id()))
    };
    let on_face = |sketch: &&PlacedSketch| matches!(sketch.placement(), SketchPlacement::Face(_));
    let shown = doc.sketches().sketches().iter().filter(|it| it.visible());
    let used = shown.filter(on_face).filter(|it| is_used(it));
    let used: Vec<_> = used.map(PlacedSketch::id).collect();
    if used.is_empty() {
        return Ok(());
    }
    doc.edit_sketches(|sketches, _, _| {
        let mut hidden = used.iter().map(|id| sketches.set_visible(*id, false));
        hidden.try_for_each(|it| it.map_err(|cause| wire_err("hide a used sketch", cause)))
    })
}

fn finish_new_body(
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
    let id = FeatureId(id);
    body_name::store(doc, eval, (command, id), values)?;
    stitch_panels::hide_originals(doc, id);
    match command {
        curve_edit::REBUILD_COMMAND => curve_edit::fit::add_locators(doc, eval, id, values),
        surface_repair::EDIT_MESH_COMMAND => hide_subset(doc, eval, (id, values)),
        _ => Ok(()),
    }
}

fn hide_subset(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (id, values): (FeatureId, &InitialPanelValues),
) -> Result<(), DomainError> {
    match surface_repair::hides_subset(values) {
        true => hide_body_of(doc, eval, id),
        false => Ok(()),
    }
}

/// The body stays in the part, and the user can show it in the browser.
fn hide_body_of(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    id: FeatureId,
) -> Result<(), DomainError> {
    let evaluated = eval.evaluate(doc)?;
    let rows = PartFeatureSlice::body_rows(doc, &evaluated)?;
    let own = rows.into_iter().filter(|row| row.feature_id == id.0);
    own.for_each(|row| doc.set_body_visible(row.key, false));
    Ok(())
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
