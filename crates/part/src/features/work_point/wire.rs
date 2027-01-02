// SPDX-License-Identifier: GPL-2.0-only
//! Typed wire create, list, scalar, and edit handlers for `WorkPoint.Coordinates` and `WorkPoint.AtReference`.

use super::{attached, linked};
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        AuthoredFeature, FeatureId,
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
        work_point::{WorkPointConstruction, cloud_anchor::cloud_of_item},
    },
    features::wire_helpers::{
        dto::{json_selector_str, reject_unsupported_choice},
        point_ref, scalar, scalar_f64_at, vec3_from, wire_err,
    },
    features::{feature_args::refuse_unused, new_datum::DatumLabel, wire_index::WorkList},
};
use oblikovati_api::{
    types::{
        WORK_POINT_CLOUD, WORK_POINT_CURVE_AND_ENTITY, WORK_POINT_ON_CURVE, WORK_POINT_ON_POINT,
        WORK_POINT_ON_SURFACE, WORK_POINT_POSITION,
    },
    wire::{
        CreateWorkPointArgs, CreateWorkPointResult, EditFeatureArgs, FeatureScalar,
        ListWorkPointsResult, METHOD_WORK_POINTS_CREATE, WorkPointInfo,
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;

/// Create a datum work point feature and return its evaluated geometric health.
pub(crate) fn create(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkPointArgs,
) -> Result<CreateWorkPointResult, DomainError> {
    let def = parse_point_def(doc, eval, req)?;
    let label = DatumLabel {
        name: &req.name,
        shows_name: req.show_name,
        visible: None,
    };
    place(doc, eval, def, label)
}

/// Add the point to the part.
pub(crate) fn place(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    def: PartFeatureDefinition,
    label: DatumLabel<'_>,
) -> Result<CreateWorkPointResult, DomainError> {
    let (id, name) = label.append(doc, WorkList::Points, def)?;
    let evaluated = eval.evaluate(doc)?;
    let (healthy, reason) = point_health(&evaluated, id);
    Ok(CreateWorkPointResult {
        index: WorkList::Points.index_of(doc, id)?,
        ref_: format!("point/{}", id.0),
        name,
        healthy,
        reason,
    })
}

/// Collect evaluated positions, constructor kinds, and health status for all work points.
pub(crate) fn list(doc: &PartDocument, eval: &EvaluatedPart) -> ListWorkPointsResult {
    let user_points = doc
        .features()
        .features()
        .iter()
        .filter(|f| f.definition().kind() == "work-point")
        .zip(WorkList::Points.origin_items()..)
        .map(|(f, index)| WorkPointInfo {
            index: index as i64,
            ..attached::with_parent(point_info(f, eval), (doc, eval), (f.id(), f.definition()))
        });
    let mut points = vec![super::super::work_plane::origin_frame::center_point(
        doc.origin_visibility(),
    )];
    points.extend(user_points);
    ListWorkPointsResult {
        points: Some(points),
    }
}

pub(crate) fn coord_scalars(
    def: &PartFeatureDefinition,
    params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Point(c) = def else {
        return Vec::new();
    };
    vec![
        scalar(0, "X", "cm", c[0].resolve(params).unwrap_or(0.0)),
        scalar(1, "Y", "cm", c[1].resolve(params).unwrap_or(0.0)),
        scalar(2, "Z", "cm", c[2].resolve(params).unwrap_or(0.0)),
    ]
}

pub(crate) fn ref_scalars(
    _def: &PartFeatureDefinition,
    _params: &ParameterSheet,
) -> Vec<FeatureScalar> {
    Vec::new()
}

pub(crate) fn edit_coordinates(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Point(coords) = def else {
        let msg = format!("Point definition, got {:?}", def.kind());
        return Err(wire_err("edit workPoint", msg));
    };
    if let Some(args) = req.args.0.as_ref().filter(|v| !v.is_null()) {
        let exp = "coordinate scalars 0..=2";
        reject_unsupported_choice(args, "edit workPoint", "frame", "ModelOrigin", exp)?;
    }
    apply_point_scalars(*coords, req).map(PartFeatureDefinition::Point)
}

fn apply_point_scalars(
    mut coords: [DatumLength; 3],
    req: &EditFeatureArgs,
) -> Result<[DatumLength; 3], DomainError> {
    let mut changed = false;
    for (idx, slot) in coords.iter_mut().enumerate() {
        if let Some(val) = scalar_f64_at(req, idx as i64) {
            *slot = DatumLength::Constant(val);
            changed = true;
        }
    }
    changed
        .then_some(coords)
        .ok_or_else(|| wire_err("edit workPoint", "coordinate scalar 0..=2"))
}

fn point_edit_args(req: &EditFeatureArgs) -> Result<&serde_json::Value, DomainError> {
    req.args
        .0
        .as_ref()
        .filter(|v| !v.is_null())
        .ok_or_else(|| wire_err("edit workPoint", "args with refs or reference"))
}

pub(crate) fn edit_at_reference(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = point_edit_args(req)?;
    reject_unsupported_choice(
        args,
        "edit workPoint",
        "mode",
        "Associative",
        "refs or reference",
    )?;
    let raw = json_selector_str(args, "refs")?.or(json_selector_str(args, "reference")?);
    let r =
        raw.ok_or_else(|| wire_err("edit workPoint", format!("refs or reference, got {args}")))?;
    on_reference(doc, r)
}

fn on_reference(doc: &PartDocument, raw: &str) -> Result<PartFeatureDefinition, DomainError> {
    if let Some((cloud, index)) = cloud_of_item(raw) {
        let anchor = doc.cloud_anchor(cloud, index)?;
        return linked::point(WorkPointConstruction::OnCloud(anchor));
    }
    match point_ref(raw) {
        Ok(point) => Ok(PartFeatureDefinition::PointAtReference(point)),
        Err(_) => linked::on_entity(raw),
    }
}

fn parse_point_def(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: &CreateWorkPointArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let is_attached = [WORK_POINT_ON_CURVE, WORK_POINT_ON_SURFACE]
        .iter()
        .any(|it| it.0 == req.kind);
    refuse_unused_args(req, is_attached)?;
    if is_attached {
        let evaluated = eval.evaluate(doc)?;
        return attached::from_request((doc, &evaluated), req);
    }
    match req.kind.as_str() {
        "" => parse_point_coords(req.at.as_deref()),
        k if k == WORK_POINT_POSITION.0 => parse_point_coords(req.at.as_deref()),
        k if k == WORK_POINT_CLOUD.0 => parse_on_cloud(doc, req),
        other => parse_linked(doc, other, req),
    }
}

fn refuse_unused_args(req: &CreateWorkPointArgs, is_attached: bool) -> Result<(), DomainError> {
    let has_references = req.kind == WORK_POINT_CURVE_AND_ENTITY.0;
    let unused = [
        ("construction", req.construction),
        ("attachment", req.attachment.is_some() && !is_attached),
        ("param", req.param.is_some() && !is_attached),
        ("uv", req.uv.is_some() && !is_attached),
        ("proximity", req.proximity.is_some() && !has_references),
    ];
    refuse_unused(METHOD_WORK_POINTS_CREATE, &unused)
}

fn parse_linked(
    doc: &PartDocument,
    kind: &str,
    req: &CreateWorkPointArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let refs = req.refs.as_deref().unwrap_or(&[]);
    if kind == WORK_POINT_ON_POINT.0 {
        return parse_on_point(doc, refs);
    }
    let near = req.proximity.as_deref();
    let near = near.map(|near| vec3_from(Some(near), [0.0; 3]));
    linked::parse(kind, refs, near.transpose()?)
}

fn parse_point_coords(raw: Option<&[f64]>) -> Result<PartFeatureDefinition, DomainError> {
    let coords = vec3_from(raw, [0.0, 0.0, 0.0])?;
    Ok(PartFeatureDefinition::Point(
        coords.map(DatumLength::Constant),
    ))
}

/// The scan point that is nearest to the given place.
fn parse_on_cloud(
    doc: &PartDocument,
    req: &CreateWorkPointArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let (Some([cloud]), Some(at)) = (req.refs.as_deref(), req.at.as_deref()) else {
        let subject = format!("create point cloud-point {:?} at {:?}", req.refs, req.at);
        return Err(wire_err(subject, "1 name of a point cloud and a place"));
    };
    let anchor = doc.nearest_cloud_anchor(cloud, vec3_from(Some(at), [0.0; 3])?)?;
    linked::point(WorkPointConstruction::OnCloud(anchor))
}

fn parse_on_point(
    doc: &PartDocument,
    refs: &[String],
) -> Result<PartFeatureDefinition, DomainError> {
    let [r] = refs else {
        return Err(wire_err("create point onPoint", "1 point ref"));
    };
    on_reference(doc, r)
}

fn point_info(
    point: &AuthoredFeature<PartFeatureDefinition>,
    eval: &EvaluatedPart,
) -> WorkPointInfo {
    let id = point.id();
    let (position, healthy, reason) = point_eval_fields(eval, id);
    WorkPointInfo {
        name: point.name().into(),
        ref_: format!("point/{}", id.0),
        visible: point.is_visible(),
        show_name: point.shows_name(),
        position,
        healthy,
        reason,
        kind: point_wire_kind(point.definition()),
        ..WorkPointInfo::default()
    }
}

fn point_eval_fields(eval: &EvaluatedPart, id: FeatureId) -> (Option<Vec<f64>>, bool, String) {
    match eval.datum_point(id) {
        // A point that lost its reference keeps its last place and tells what it lost (#4405).
        Ok(p) => {
            let reason = eval.feature_defect_text(id);
            (Some(p.to_vec()), reason.is_empty(), reason)
        }
        Err(err) => (None, false, eval.datum_reason(id, &err)),
    }
}

fn point_wire_kind(def: &PartFeatureDefinition) -> String {
    match def {
        PartFeatureDefinition::WorkPoint(_) => linked::described(def).0,
        PartFeatureDefinition::PointAtReference(_) => WORK_POINT_ON_POINT.0.into_owned(),
        _ => WORK_POINT_POSITION.0.into_owned(),
    }
}

fn point_health(eval: &EvaluatedPart, id: FeatureId) -> (bool, String) {
    let (_, healthy, reason) = point_eval_fields(eval, id);
    (healthy, reason)
}
