// SPDX-License-Identifier: GPL-2.0-only
//! Apply desktop extrusion requests through the public typed feature command.
use super::*;
#[path = "owner_extrusion_profile_hover.rs"]
pub(crate) mod owner_extrusion_profile_hover;
pub(super) use owner_extrusion_profile_hover::ExtrusionProfileHover as ProfileHover;
impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Configure one policy for preview, feature creation and replay.
    /// Example: `owner.with_extrusion_policy(policy)?`.
    pub fn with_extrusion_policy(
        mut self,
        policy: oblikovati_martensite::PrismResolutionPolicy,
    ) -> Result<Self, String> {
        let policy = policy.validate()?;
        self.part_scenes.use_certified_resolution(policy)?;
        self.extrusion_access = Some(crate::part_scene::extrusion::CertifiedExtrudeAccess(policy));
        self.fillet_access = Some(oblikovati_automation::CertifiedFilletAccess::new(policy)?);
        Ok(self)
    }

    pub(super) fn validate_extrusion_distance_from_gui(
        &mut self,
        document: u64,
        distance: &str,
        second_distance: Option<&str>,
    ) -> Result<bool, String> {
        if self.files.workspace().active_document() != Some(document) {
            return Err(format!(
                "extrude document {document}: expected the active document"
            ));
        }
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let snapshot = session.snapshot();
        let evaluated = oblikovati_automation::evaluated_extrude_distance(snapshot, distance);
        let engineering = evaluated.as_ref().ok().map(|&length| {
            let parameters = &snapshot.parameters;
            use oblikovati_model::quantity::{Dimension, Quantity};
            oblikovati_gui::GuiParameterEngineering {
                nominal: Quantity::new(length, Dimension::Length),
                units: std::sync::Arc::new(parameters.units().clone()),
                default_precision: parameters.settings().linear_dimension_precision.clamp(0, 8)
                    as u8,
            }
        });
        let error = evaluated
            .and_then(|_| {
                second_distance.map_or(Ok(()), |distance| {
                    oblikovati_automation::validate_extrude_distance(snapshot, distance)
                        .map_err(|cause| oblikovati_api::Error(format!("Distance B: {cause}")))
                })
            })
            .err()
            .map(|cause| cause.to_string());
        self.extrusion_distance_validation = Some((
            session.generation(),
            oblikovati_gui::GuiExtrudeDistanceValidation {
                generation: session.generation(),
                document,
                distance: distance.into(),
                second_distance: second_distance.map(str::to_owned),
                engineering,
                error,
            },
        ));
        Ok(true)
    }
    pub(super) fn create_extrusion_from_gui(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        profile: i64,
        distance: &str,
        direction: oblikovati_gui::GuiExtrudeDirection,
        second_distance: Option<&str>,
    ) -> Result<bool, String> {
        self.clear_extrusion_preview();
        let request = self.extrusion_request(
            document,
            sketch,
            profile,
            distance,
            direction,
            second_distance,
        )?;
        oblikovati_api::client::Client::new(self.document_host())
            .features()
            .add_feature(&request)
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
    pub(super) fn extrusion_request(
        &self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        profile: i64,
        distance: &str,
        direction: oblikovati_gui::GuiExtrudeDirection,
        second_distance: Option<&str>,
    ) -> Result<oblikovati_api::wire::featureargs::Extrude, String> {
        use oblikovati_gui::GuiExtrudeDirection::*;
        if (direction == Asymmetric) != second_distance.is_some()
            || second_distance.is_some_and(|value| value.trim().is_empty())
        {
            return Err(format!(
                "extrusion {direction:?}: expected Distance B only in Asymmetric mode"
            ));
        }
        Ok(oblikovati_api::wire::featureargs::Extrude {
            sketch_index: self.extrusion_sketch_index(document, sketch)?,
            profile_index: profile,
            distance: distance.into(),
            second_distance: second_distance.unwrap_or_default().into(),
            direction: match direction {
                Positive | Asymmetric => "",
                Negative => "negative",
                Symmetric => "symmetric",
            }
            .into(),
            ..Default::default()
        })
    }
    pub(super) fn extrusion_draft_request(
        &self,
        draft: &oblikovati_gui::GuiExtrudePreview,
    ) -> Result<oblikovati_api::wire::featureargs::Extrude, String> {
        use oblikovati_gui::GuiExtrudeReferenceExtent::{
            DistanceFromPlane, FromTo, ThroughAll, ToFace,
        };
        if matches!(
            draft.reference_extent,
            None | Some(ThroughAll | DistanceFromPlane { .. })
        ) {
            let mut request = self.extrusion_request(
                draft.document,
                draft.sketch,
                draft.profile,
                &draft.distance,
                draft.direction,
                draft.second_distance.as_deref(),
            )?;
            if let Some(operation) = draft.operation {
                request.operation = operation.to_string().to_ascii_lowercase();
            }
            match &draft.reference_extent {
                Some(ThroughAll) => request.extent = "through-all".into(),
                Some(DistanceFromPlane { from }) => {
                    request.extent = "distance-from-face".into();
                    request.to_face.clone_from(from);
                }
                _ => {}
            }
            return Ok(request);
        }
        let (extent, from, to) = match &draft.reference_extent {
            Some(ToFace { to }) => ("to-face", "", to),
            Some(FromTo { from, to }) => ("from-to", from.as_str(), to),
            _ => return Err("extrusion extent: expected a face reference".into()),
        };
        Ok(oblikovati_api::wire::featureargs::Extrude {
            sketch_index: self.extrusion_sketch_index(draft.document, draft.sketch)?,
            profile_index: draft.profile,
            extent: extent.into(),
            from_face: from.into(),
            to_face: to.clone(),
            ..Default::default()
        })
    }
    pub(super) fn extrusion_draft_args(
        &self,
        draft: &oblikovati_gui::GuiExtrudePreview,
    ) -> Result<oblikovati_automation::ExtrudeArgs, String> {
        use oblikovati_gui::GuiExtrudeReferenceExtent::Directional;
        if let Some(Directional { first, second }) = &draft.reference_extent {
            let mut args = oblikovati_automation::ExtrudeArgs {
                sketch_index: self.extrusion_sketch_index(draft.document, draft.sketch)?,
                profile_index: draft.profile,
                direction: match draft.direction {
                    oblikovati_gui::GuiExtrudeDirection::Negative => "negative",
                    _ => "positive",
                }
                .into(),
                operation: draft
                    .operation
                    .map(|op| op.to_string().to_ascii_lowercase())
                    .unwrap_or_default(),
                target_body: draft.target_body.clone().unwrap_or_default(),
                flip_side_to_cut: draft.flip_side_to_cut,
                taper: draft.taper.clone().unwrap_or_default(),
                ..Default::default()
            };
            apply_gui_end_condition_1(&mut args, first);
            if let Some(cond2) = second {
                apply_gui_end_condition_2(&mut args, cond2);
            }
            return Ok(args);
        }
        let wire = self.extrusion_draft_request(draft)?;
        let mut args = oblikovati_automation::ExtrudeArgs::from(&wire);
        if let Some(operation) = draft.operation {
            args.operation = operation.to_string().to_ascii_lowercase();
            args.target_body = draft.target_body.clone().unwrap_or_default();
        }
        args.flip_side_to_cut = draft.flip_side_to_cut;
        if let Some(taper) = &draft.taper {
            args.taper = taper.clone();
        }
        Ok(args)
    }
    pub(super) fn commit_extrusion_draft(
        &mut self,
        draft: &oblikovati_gui::GuiExtrudePreview,
        body_name: Option<&str>,
        keep_sketch: bool,
    ) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(draft.document)
            .map_err(|cause| cause.to_string())?;
        if self.extrusion_draft_preview.as_ref() != Some(draft)
            || draft.generation != Some(session.generation())
        {
            return Err("extrusion draft: expected its current certified preview".into());
        }
        let needs_extended = !draft.additional_profiles.is_empty()
            || draft.flip_side_to_cut
            || draft.target_body.is_some()
            || draft.taper.is_some()
            || (draft.operation.is_some() && draft.reference_extent.is_some())
            || matches!(
                draft.reference_extent,
                Some(oblikovati_gui::GuiExtrudeReferenceExtent::Directional { .. })
            );
        if needs_extended {
            if !draft.additional_profiles.is_empty() && body_name.is_some() {
                return Err("Body Name applies to a single new solid".into());
            }
            let args = self.extrusion_draft_args(draft)?;
            let backend = self
                .extrusion_access
                .as_ref()
                .ok_or("expected certified Extrude access")?;
            let prepared = oblikovati_automation::prepare_owned_extrusion_args(
                &mut self.files,
                draft.document,
                backend,
                &args,
                &draft.additional_profiles,
                Some(&mut self.part_scenes),
            )
            .map_err(|cause| cause.to_string())?;
            oblikovati_automation::commit_prepared_extrusion(
                &mut self.files,
                draft.document,
                backend,
                prepared,
                keep_sketch,
            )
            .map_err(|cause| cause.to_string())?;
            self.clear_extrusion_preview();
            return Ok(true);
        }
        let request = self.extrusion_draft_request(draft)?;
        self.clear_extrusion_preview();
        let client = oblikovati_api::client::Client::new(self.document_host());
        let result = if body_name.is_some() || keep_sketch {
            create_with_properties(&client, &request, body_name, keep_sketch)
        } else {
            client.features().add_feature(&request).map(|_| ())
        };
        result.map_err(|cause| cause.to_string())?;
        Ok(true)
    }
    pub(super) fn prepare_grouped_extrusion(
        &mut self,
        draft: &oblikovati_gui::GuiExtrudePreview,
        _request: &oblikovati_api::wire::featureargs::Extrude,
    ) -> Result<oblikovati_automation::PreparedExtrusion, String> {
        let session = self
            .files
            .workspace()
            .session(draft.document)
            .map_err(|cause| cause.to_string())?;
        if draft.generation != Some(session.generation())
            || session.in_transaction()
            || draft.operation.is_some()
        {
            return Err("Extrude: expected a current New Solid draft".into());
        }
        let args = self.extrusion_draft_args(draft)?;
        let backend = self
            .extrusion_access
            .as_ref()
            .ok_or("expected certified Extrude access")?;
        oblikovati_automation::prepare_owned_extrusion_args(
            &mut self.files,
            draft.document,
            backend,
            &args,
            &draft.additional_profiles,
            Some(&mut self.part_scenes),
        )
        .map_err(|cause| cause.to_string())
    }

    fn extrusion_sketch_index(
        &self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
    ) -> Result<i64, String> {
        let workspace = self.files.workspace();
        if workspace.active_document() != Some(document) {
            return Err(format!(
                "extrude document {document}: expected the active document"
            ));
        }
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let index = session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .position(|row| row.id() == sketch)
            .ok_or_else(|| {
                format!("extrude sketch {sketch:?}: expected a sketch in document {document}")
            })?;
        i64::try_from(index)
            .map_err(|_| format!("sketch index {index}: expected a signed API index"))
    }
}

fn create_with_properties<T: oblikovati_api::client::Caller>(
    client: &oblikovati_api::client::Client<T>,
    request: &oblikovati_api::wire::featureargs::Extrude,
    name: Option<&str>,
    keep_sketch: bool,
) -> Result<(), oblikovati_api::Error> {
    use oblikovati_api::wire::{SetSketchPropertyArgs, TransactionBeginArgs};
    let named_body = name
        .map(|name| current_solid_bodies(client).map(|before| (name, before)))
        .transpose()?;
    let transactions = client.transactions();
    transactions.begin(&TransactionBeginArgs {
        label: "Create extrusion".into(),
    })?;
    let apply = || {
        client.features().add_feature(request)?;
        if let Some((name, before)) = named_body {
            name_new_solid(client, name, &before)?;
        }
        if keep_sketch {
            client.sketch().set_property(&SetSketchPropertyArgs {
                sketch_index: request.sketch_index,
                property: "visible".into(),
                value: true.to_string(),
            })?;
        }
        Ok(())
    };
    match apply() {
        Ok(()) => transactions.end().map(|_| ()),
        Err(cause) => match transactions.abort() {
            Ok(_) => Err(cause),
            Err(abort) => Err(oblikovati_api::Error(format!(
                "{cause}. Aborting the extrusion also failed: {abort}"
            ))),
        },
    }
}

fn current_solid_bodies<T: oblikovati_api::client::Caller>(
    client: &oblikovati_api::client::Client<T>,
) -> Result<Vec<oblikovati_api::wire::BodyInfo>, oblikovati_api::Error> {
    client
        .body()
        .list(&oblikovati_api::json::EmptyObject {})
        .map(|result| result.bodies.unwrap_or_default())
}

fn name_new_solid<T: oblikovati_api::client::Caller>(
    client: &oblikovati_api::client::Client<T>,
    name: &str,
    before: &[oblikovati_api::wire::BodyInfo],
) -> Result<(), oblikovati_api::Error> {
    let after = current_solid_bodies(client)?;
    let mut added = after
        .iter()
        .filter(|body| before.iter().all(|original| original.key != body.key));
    let (Some(body), None) = (added.next(), added.next()) else {
        return Err(oblikovati_api::Error(format!(
            "extrude Body Name {name:?}: expected one new solid"
        )));
    };
    client
        .body()
        .rename(&oblikovati_api::wire::BodyRenameArgs {
            body_index: body.index,
            name: name.into(),
        })?;
    Ok(())
}

fn apply_gui_end_condition_1(
    args: &mut oblikovati_automation::ExtrudeArgs,
    cond: &oblikovati_gui::GuiExtrudeEndCondition,
) {
    use oblikovati_gui::GuiExtrudeEndCondition::*;
    match cond {
        Blind { distance } => {
            args.extent = "blind".into();
            args.distance = distance.clone();
        }
        ThroughAll => args.extent = "through-all".into(),
        UpToNext => args.extent = "up-to-next".into(),
        UpToSurface { target } => {
            args.extent = "up-to-surface".into();
            args.to_face = target.clone();
        }
        OffsetFromSurface {
            target,
            offset,
            reverse_offset,
        } => {
            args.extent = "offset-from-surface".into();
            args.to_face = target.clone();
            args.offset = offset.clone();
            args.reverse_offset = *reverse_offset;
        }
        UpToVertex { point } => {
            args.extent = "up-to-vertex".into();
            args.to_vertex = point.clone();
        }
        UpToBody { target } => {
            args.extent = "up-to-body".into();
            args.to_body = target.clone().unwrap_or_default();
        }
    }
}

fn apply_gui_end_condition_2(
    args: &mut oblikovati_automation::ExtrudeArgs,
    cond: &oblikovati_gui::GuiExtrudeEndCondition,
) {
    use oblikovati_gui::GuiExtrudeEndCondition::*;
    match cond {
        Blind { distance } => {
            args.extent2 = "blind".into();
            args.distance2 = distance.clone();
        }
        ThroughAll => args.extent2 = "through-all".into(),
        UpToNext => args.extent2 = "up-to-next".into(),
        UpToSurface { target } => {
            args.extent2 = "up-to-surface".into();
            args.to_face2 = target.clone();
        }
        OffsetFromSurface {
            target,
            offset,
            reverse_offset,
        } => {
            args.extent2 = "offset-from-surface".into();
            args.to_face2 = target.clone();
            args.offset2 = offset.clone();
            args.reverse_offset2 = *reverse_offset;
        }
        UpToVertex { point } => {
            args.extent2 = "up-to-vertex".into();
            args.to_vertex2 = point.clone();
        }
        UpToBody { target } => {
            args.extent2 = "up-to-body".into();
            args.to_body2 = target.clone().unwrap_or_default();
        }
    }
}
