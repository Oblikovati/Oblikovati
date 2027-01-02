// SPDX-License-Identifier: GPL-2.0-only
//! A point on a curve or a surface in the API: the parent, the parameters, and the directions of
//! the parent at the point (#4430).

use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
        work_plane::{WorkPlaneFaceReference, WorkPlaneSurfaceReference, WorkPlaneTopologyRef},
        work_point::{PointAttachment, SketchCurveRef, WorkPointConstruction},
    },
    features::{
        feature_args::refuse_unused,
        wire_helpers::{vec3_from, wire_err},
        wire_surfacing_refs::{is_empty_ref, locate_curve_slot, locate_surface_slot},
    },
    history::DocumentEditHistory,
    identity::DocumentGuid,
    kernel::{
        NamedSolid,
        body_queries::{
            attached_place::{
                AttachedPlace, PlaceFrame, parameter_near, parameters_near, place_on_edge,
                place_on_face,
            },
            decode_hex_key, hex_key,
        },
    },
};
use martensite_tkbrep::topods::Shape;
use oblikovati_api::{
    types::WORK_POINT_ON_SURFACE,
    wire::{
        CreateWorkPointArgs, EditWorkFeatureArgs, WorkPointFrame, WorkPointInfo,
        featureargs::SurfacingEntityRef,
    },
};
use oblikovati_foundation::DomainError;

/// The evaluated part, and the same part with its inputs.
pub(super) type Evaluated<'a> = (&'a PartDocument, &'a EvaluatedPart);

const PLACE: &str = "a point on a curve or a surface";

/// The geometry that a request selects.
pub(super) enum Parent {
    Edge(WorkPlaneTopologyRef, Shape),
    SketchCurve(SketchCurveRef, Shape),
    Surface(WorkPlaneSurfaceReference, Shape),
}

/// Where a request puts a point on its parent.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ParentPlace<'a> {
    pub(super) param: Option<f64>,
    pub(super) uv: Option<&'a [f64]>,
    /// Without parameters, the point goes to the place that is nearest to this one (cm).
    pub(super) near: Option<[f64; 3]>,
}

fn refuse(cause: impl std::fmt::Display) -> DomainError {
    wire_err(PLACE, cause)
}

impl Parent {
    /// The curve that `selector` tells.
    ///
    /// Example: `let parent = Parent::curve((doc, &evaluated), &selector)?;`
    pub(super) fn curve(
        part @ (doc, evaluated): Evaluated<'_>,
        selector: &SurfacingEntityRef,
    ) -> Result<Self, DomainError> {
        if let Some(index) = selector.sketch_index.as_deref() {
            let sketches = doc.sketches();
            let sketch = sketches.at_path_index(*index).map_err(refuse)?;
            let curve = SketchCurveRef::numbered(sketches, sketch, selector.entity_id);
            return Self::sketch_curve(evaluated, doc, curve.map_err(refuse)?);
        }
        let (feature, number, key) = locate_curve_slot(doc, evaluated, selector, PLACE)?;
        let named = Named {
            keys: NamedSolid::edge_reference_keys,
            shape: NamedSolid::native_edge,
        };
        let (key, edge) = named.find(part.1, feature, (number, &key))?;
        let key = WorkPlaneTopologyRef::edge(key).map_err(refuse)?;
        Ok(Self::Edge(key, edge))
    }

    /// The surface that `selector` tells.
    ///
    /// Example: `let parent = Parent::surface((doc, &evaluated), &selector)?;`
    pub(super) fn surface(
        (doc, evaluated): Evaluated<'_>,
        selector: &SurfacingEntityRef,
    ) -> Result<Self, DomainError> {
        let (feature, number, key) = locate_surface_slot(doc, evaluated, selector, PLACE)?;
        let named = Named {
            keys: NamedSolid::face_reference_keys,
            shape: NamedSolid::native_face,
        };
        let (key, shape) = named.find(evaluated, feature, (number, &key))?;
        let face = WorkPlaneFaceReference::new(key).map_err(refuse)?;
        Ok(Self::Surface(WorkPlaneSurfaceReference { face }, shape))
    }

    fn sketch_curve(
        evaluated: &EvaluatedPart,
        doc: &PartDocument,
        curve: SketchCurveRef,
    ) -> Result<Self, DomainError> {
        let datums = evaluated.evaluation().datum_evaluation();
        let edge = curve.edge(doc.sketches(), &datums).map_err(refuse)?;
        Ok(Self::SketchCurve(curve, edge))
    }

    /// The curve or the surface that `selector` tells. Only `has_uv` and the key tell which one.
    fn selected(
        part: Evaluated<'_>,
        selector: &SurfacingEntityRef,
        has_uv: bool,
    ) -> Result<Self, DomainError> {
        let is_curve = selector.sketch_index.is_some()
            || (!has_uv && locate_curve_slot(part.0, part.1, selector, PLACE).is_ok());
        match is_curve {
            true => Self::curve(part, selector),
            false => Self::surface(part, selector),
        }
    }

    /// The parent that a point has already.
    ///
    /// Example: `let parent = Parent::of((doc, &evaluated), attachment)?;`
    pub(super) fn of(
        part @ (doc, evaluated): Evaluated<'_>,
        attachment: &PointAttachment,
    ) -> Result<Self, DomainError> {
        match attachment {
            PointAttachment::SketchCurve { curve, .. } => {
                Self::sketch_curve(evaluated, doc, *curve)
            }
            PointAttachment::Edge { edge, .. } => {
                Self::curve(part, &body_selector(edge.source(), edge.key()))
            }
            PointAttachment::Surface { surface, .. } => {
                let face = &surface.face;
                Self::surface(part, &body_selector(face.source(), face.key()))
            }
        }
    }

    /// The point on this parent. A place past the ends of the geometry is refused.
    ///
    /// Example: `let point = parent.point(ParentPlace { param: Some(0.5), ..Default::default() })?;`
    pub(super) fn point(self, at: ParentPlace<'_>) -> Result<PartFeatureDefinition, DomainError> {
        let is_surface = matches!(self, Self::Surface(..));
        let other = [("uv", at.uv.is_some()), ("param", at.param.is_some())];
        refuse_unused(PLACE, &[other[usize::from(is_surface)]])?;
        let attachment = match self {
            Self::Edge(edge, shape) => PointAttachment::Edge {
                edge,
                param: curve_parameter(&shape, at)?,
            },
            Self::SketchCurve(curve, shape) => PointAttachment::SketchCurve {
                curve,
                param: curve_parameter(&shape, at)?,
            },
            Self::Surface(surface, shape) => PointAttachment::Surface {
                surface,
                uv: surface_parameters(&shape, at)?,
            },
        };
        super::linked::point(WorkPointConstruction::Attached(attachment))
    }
}

type Keys = Vec<Vec<u8>>;

/// The keys of the edges or the faces of a body, and the shape of a key.
struct Named {
    keys: fn(&NamedSolid, &DocumentEditHistory, DocumentGuid) -> Result<Keys, String>,
    shape: for<'a> fn(
        &'a NamedSolid,
        &'a DocumentEditHistory,
        DocumentGuid,
        &[u8],
    ) -> Result<&'a Shape, String>,
}

impl Named {
    /// The key of one entity, and its shape. The key of a body tells the entity with the `number`.
    fn find(
        &self,
        part: &EvaluatedPart,
        feature: FeatureId,
        (number, key): (usize, &str),
    ) -> Result<(Vec<u8>, Shape), DomainError> {
        let origin: (&DocumentEditHistory, _) = (part.scope(), part.document_guid());
        let selected = decode_hex_key(key).unwrap_or_default();
        let slots = part.evaluation().ordered_body_slots();
        for (_, body) in slots.filter(|((owner, _), _)| *owner == feature) {
            let found = self.find_in(body, origin, (number, &selected));
            if let Some(found) = found.map_err(refuse)? {
                return Ok(found);
            }
        }
        let expected = format!("a curve or a surface {number} of {feature:?}, got {key:?}");
        Err(refuse(expected))
    }

    fn find_in(
        &self,
        body: &NamedSolid,
        (scope, guid): (&DocumentEditHistory, DocumentGuid),
        (number, selected): (usize, &[u8]),
    ) -> Result<Option<(Vec<u8>, Shape)>, String> {
        let mut keys = (self.keys)(body, scope, guid)?;
        let body_key = body.body_reference_key(scope, guid).unwrap_or_default();
        let takes_number = selected.is_empty() || body_key == selected;
        let place = keys.iter().position(|known| *known == selected);
        let place = place.or_else(|| takes_number.then_some(number));
        let Some(place) = place.filter(|place| *place < keys.len()) else {
            return Ok(None);
        };
        let key = keys.swap_remove(place);
        let shape = (self.shape)(body, scope, guid, &key)?.clone();
        Ok(Some((key, shape)))
    }
}

fn no_place() -> DomainError {
    refuse("the parameters, or a place to start from")
}

fn require_in_range(place: &AttachedPlace, parameters: &[f64]) -> Result<(), DomainError> {
    match place.is_out_of_range {
        true => Err(refuse(format!(
            "parameters in the range of the geometry, got {parameters:?}"
        ))),
        false => Ok(()),
    }
}

fn curve_parameter(edge: &Shape, at: ParentPlace<'_>) -> Result<f64, DomainError> {
    let near = || {
        let place = at.near.ok_or_else(no_place)?;
        parameter_near(edge, place).map_err(refuse)
    };
    let param = at.param.map_or_else(near, Ok)?;
    require_in_range(&place_on_edge(edge, param).map_err(refuse)?, &[param])?;
    Ok(param)
}

fn surface_parameters(face: &Shape, at: ParentPlace<'_>) -> Result<[f64; 2], DomainError> {
    let uv = match (at.uv, at.near) {
        (Some(&[u, v]), _) => [u, v],
        (Some(other), _) => {
            return Err(refuse(format!("the two parameters u and v, got {other:?}")));
        }
        (None, Some(place)) => parameters_near(face, place).map_err(refuse)?,
        (None, None) => return Err(no_place()),
    };
    require_in_range(&place_on_face(face, uv).map_err(refuse)?, &uv)?;
    Ok(uv)
}

/// The attachment of a create request.
///
/// Example: `let selector = required(req.attachment.as_deref())?;`
pub(super) fn required(
    selector: Option<&SurfacingEntityRef>,
) -> Result<&SurfacingEntityRef, DomainError> {
    let selector = selector.filter(|selector| !is_empty_ref(selector));
    selector.ok_or_else(|| refuse("an attachment with a curve or a surface"))
}

fn body_selector(feature: FeatureId, key: &[u8]) -> SurfacingEntityRef {
    SurfacingEntityRef {
        feature_id: feature.0,
        reference_key: hex_key(key),
        ..Default::default()
    }
}

/// The parent of a point; nothing for a sketch curve that the user deleted.
fn selector_of(doc: &PartDocument, attachment: &PointAttachment) -> Option<SurfacingEntityRef> {
    let curve = match attachment {
        PointAttachment::Edge { edge, .. } => {
            return Some(body_selector(edge.source(), edge.key()));
        }
        PointAttachment::Surface { surface, .. } => {
            return Some(body_selector(surface.face.source(), surface.face.key()));
        }
        PointAttachment::SketchCurve { curve, .. } => curve,
    };
    let sketches = doc.sketches();
    Some(SurfacingEntityRef {
        sketch_index: Some(Box::new(sketches.path_index(curve.sketch).ok()?)),
        entity_id: u64::try_from(curve.number(sketches)?).ok()?,
        ..Default::default()
    })
}

/// The point of a create request with the kind "on-curve" or "on-surface".
///
/// Example: `let definition = from_request((doc, &evaluated), &request)?;`
pub(super) fn from_request(
    part: Evaluated<'_>,
    req: &CreateWorkPointArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let selector = required(req.attachment.as_deref())?;
    let parent = match req.kind == WORK_POINT_ON_SURFACE.0 {
        true => Parent::surface(part, selector)?,
        false => Parent::curve(part, selector)?,
    };
    let near = req.at.as_deref().map(|at| vec3_from(Some(at), [0.0; 3]));
    parent.point(ParentPlace {
        param: req.param.as_deref().copied(),
        uv: req.uv.as_deref(),
        near: near.transpose()?,
    })
}

/// The point of an edit request, or nothing when the request does not change its place. A place
/// makes the point free, and new parameters keep it on its parent or put it on a new one.
///
/// Example: `let changed = edited((doc, &evaluated), id, &request)?;`
pub(in crate::features) fn edited(
    part: Evaluated<'_>,
    id: FeatureId,
    req: &EditWorkFeatureArgs,
) -> Result<Option<PartFeatureDefinition>, DomainError> {
    let is_attached = req.attachment.is_some() || req.param.is_some() || req.uv.is_some();
    match req.at.as_deref() {
        Some(at) => {
            let unused = [("attachment, param or uv", is_attached)];
            refuse_unused("workFeatures.edit with a place", &unused)?;
            let at = vec3_from(Some(at), [0.0; 3])?.map(DatumLength::Constant);
            Ok(Some(PartFeatureDefinition::Point(at)))
        }
        None if is_attached => moved(part, id, req).map(Some),
        None => Ok(None),
    }
}

/// The point `id` at new parameters, on its own parent or on the one of the request.
fn moved(
    part @ (doc, evaluated): Evaluated<'_>,
    id: FeatureId,
    req: &EditWorkFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let (param, uv) = (req.param.as_deref().copied(), req.uv.as_deref());
    let selector = req.attachment.as_deref();
    let parent = match selector.map(|it| required(Some(it))).transpose()? {
        Some(selector) => Parent::selected(part, selector, uv.is_some())?,
        None => Parent::of(part, attachment_of(doc, id)?)?,
    };
    let near = evaluated.datum_point(id).ok();
    parent.point(ParentPlace { param, uv, near })
}

fn attachment_of(doc: &PartDocument, id: FeatureId) -> Result<&PointAttachment, DomainError> {
    let point = doc.features().get(id).map_err(refuse)?;
    let attachment = attachment_in(point.definition());
    attachment.ok_or_else(|| refuse("an attachment, because the point is free"))
}

fn attachment_in(definition: &PartFeatureDefinition) -> Option<&PointAttachment> {
    match definition {
        PartFeatureDefinition::WorkPoint(point) => point.attachment(),
        _ => None,
    }
}

/// Add the parent, the parameters, and the directions to the row of the point `id`.
///
/// Example: `let row = with_parent(row, (doc, &evaluated), (id, definition));`
pub(super) fn with_parent(
    mut row: WorkPointInfo,
    (doc, evaluated): Evaluated<'_>,
    (id, definition): (FeatureId, &PartFeatureDefinition),
) -> WorkPointInfo {
    let Some(attachment) = attachment_in(definition) else {
        return row;
    };
    row.attachment = selector_of(doc, attachment).map(Box::new);
    match attachment.parameters() {
        &[param] => row.param = Some(Box::new(param)),
        uv => row.uv = Some(uv.to_vec()),
    }
    if let Some(place) = evaluated.attached_place(id) {
        row.out_of_range = place.is_out_of_range;
        row.outside_trim = place.is_outside_trim;
        row.frame = place.frame.map(|frame| Box::new(wire_frame(frame)));
    }
    row
}

fn wire_frame(frame: PlaceFrame) -> WorkPointFrame {
    match frame {
        PlaceFrame::Curve {
            tangent,
            normal,
            binormal,
        } => WorkPointFrame {
            binormal: Some(Box::new(binormal)),
            ..along(tangent, normal)
        },
        PlaceFrame::Surface {
            tangent_u,
            tangent_v,
            normal,
        } => WorkPointFrame {
            tangent_v: Some(Box::new(tangent_v)),
            ..along_u(tangent_u, normal)
        },
    }
}

fn along(tangent: [f64; 3], normal: [f64; 3]) -> WorkPointFrame {
    WorkPointFrame {
        normal,
        tangent: Some(Box::new(tangent)),
        ..Default::default()
    }
}

fn along_u(tangent_u: [f64; 3], normal: [f64; 3]) -> WorkPointFrame {
    WorkPointFrame {
        normal,
        tangent_u: Some(Box::new(tangent_u)),
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "attached_tests.rs"]
mod tests;
