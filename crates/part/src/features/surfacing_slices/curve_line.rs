// SPDX-License-Identifier: GPL-2.0-only
//! The line along which a fillet or a flange goes: curves on one surface, which they also name. A
//! tool that rolls an edge also takes the edges of that surface (#4405).
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, edge_nurbs},
    },
    features::{
        panel_input::PanelInput,
        spec::{InitialPanelValues, PartSliceSpec, sel_val},
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            ResolvedCurveInput, ResolvedSurfaceInput, resolve_curve_input, resolve_surface_input,
        },
    },
    kernel::{NamedSolid, body_queries::hex_key},
    surfacing::{
        ClassAContinuityTolerances, NurbsCurve3D, primary_surfaces::NurbsSurfacePatch,
        trim_extend::cos::closest_point_on_patch,
    },
    tolerances, vec3,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

/// The panel field and the argument of the line in the tools with one line.
pub(crate) const CONTACT_CURVES: &str = "contactCurves";
/// The number of parts of a curve in the test that it is on a surface.
const PARTS: usize = 16;
const CM_PER_MM: f64 = 0.1;

type Part<'a> = (&'a mut PartDocument, &'a mut PartEvaluationService);

/// What a tool does with an edge of a surface.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EdgeUse {
    /// The tool needs the surface on the two sides of the line.
    Refused,
    /// The line can be the edge, and its surface is the one that the edge bounds.
    Taken,
}

/// The selection of a line: the curves, their name in a refusal, and the rules of the tool.
pub(super) struct LineRequest<'a> {
    pub(super) items: Option<&'a [SurfacingEntityRef]>,
    pub(super) label: String,
    pub(super) edges: EdgeUse,
    /// Also take the curves that continue the selected ones.
    pub(super) chain: bool,
}

/// The curves in the order of the line, their references, and the surface that has them.
pub(super) struct CurveLine {
    pub(super) curves: Vec<NurbsCurve3D>,
    pub(super) references: Vec<SurfacingGeometryRef>,
    pub(super) host: ResolvedSurfaceInput,
}

/// Why a selected curve cannot be the line.
enum Misplaced {
    /// It is on no surface.
    Free,
    /// It is an edge of a surface, thus the fillet would have no place on it.
    Boundary,
    /// It is an edge between two or more surfaces, thus it does not tell the surface.
    Shared,
}

/// Read the curves of a line and find their surface.
pub(super) fn curve_line(
    (doc, eval): Part<'_>,
    request: &LineRequest<'_>,
) -> Result<CurveLine, DomainError> {
    let (given, label) = (request.items.unwrap_or_default(), &request.label);
    let first = given.first();
    let first = first.ok_or_else(|| wire_err(label, "one or more curves on a surface"))?;
    let mut line = first_curve((doc, eval), first, (&format!("{label}[0]"), request.edges))?;
    for (index, item) in given.iter().enumerate().skip(1) {
        let label = format!("{label}[{index}]");
        line.push(resolve_curve_input(doc, eval, item, &label)?, &label)?;
    }
    if request.chain {
        line.add_chain((doc, eval), request)?;
    }
    Ok(line)
}

fn first_curve(
    (doc, eval): Part<'_>,
    item: &SurfacingEntityRef,
    (label, edges): (&str, EdgeUse),
) -> Result<CurveLine, DomainError> {
    let curve = resolve_curve_input(doc, eval, item, label)?;
    let host = host_surface((doc, eval), &curve, (label, edges))?;
    let host = host.map_err(|why| refusal(&why, label))?;
    Ok(CurveLine {
        curves: vec![curve.curve],
        references: curve.geom_ref.into_iter().collect(),
        host,
    })
}

fn refusal(why: &Misplaced, label: &str) -> DomainError {
    let expected = match why {
        Misplaced::Free => "a curve on surface, got a free curve",
        Misplaced::Boundary => {
            "a curve inside a surface, got an edge: the contact line must lie inside the first \
             surface set"
        }
        Misplaced::Shared => "an edge of one surface, got an edge between two or more surfaces",
    };
    wire_err(label, expected)
}

/// The surface that has `curve`. Such a curve is an edge of it, a free edge in the body of its
/// surface, or the projection that another feature made on a surface.
fn host_surface(
    (doc, eval): Part<'_>,
    curve: &ResolvedCurveInput,
    (label, edges): (&str, EdgeUse),
) -> Result<Result<ResolvedSurfaceInput, Misplaced>, DomainError> {
    let part = eval.evaluate(doc)?;
    let reference = curve.geom_ref.as_ref();
    let Some((solid, edge)) = reference.and_then(|it| edge_of(&part, it)) else {
        return Ok(Err(Misplaced::Free));
    };
    let faces = faces_at(&part, solid, &edge);
    let mut keys = match bounded_face(faces, edges) {
        Some(Ok(face)) => vec![face],
        Some(Err(why)) => return Ok(Err(why)),
        None => face_keys(&part, solid),
    };
    keys.extend(reference.and_then(|it| projection_target(doc, it)));
    let found = surface_under((doc, eval), keys, &curve.curve, label)?;
    Ok(found.ok_or(Misplaced::Free))
}

/// The one face that an edge bounds, for a tool that takes edges. Nothing for a curve without a
/// face.
fn bounded_face(mut faces: Vec<String>, edges: EdgeUse) -> Option<Result<String, Misplaced>> {
    let face = faces.pop()?;
    Some(match (faces.is_empty(), edges) {
        (_, EdgeUse::Refused) => Err(Misplaced::Boundary),
        (true, EdgeUse::Taken) => Ok(face),
        (false, EdgeUse::Taken) => Err(Misplaced::Shared),
    })
}

/// The first of the faces `keys` that has `curve` on its surface.
fn surface_under(
    (doc, eval): Part<'_>,
    keys: Vec<String>,
    curve: &NurbsCurve3D,
    label: &str,
) -> Result<Option<ResolvedSurfaceInput>, DomainError> {
    for key in keys {
        let surface = resolve_surface_input(doc, eval, &entity(key), label)?;
        if is_on(&surface.patch, curve) {
            return Ok(Some(surface));
        }
    }
    Ok(None)
}

fn entity(reference_key: String) -> SurfacingEntityRef {
    SurfacingEntityRef {
        reference_key,
        ..Default::default()
    }
}

/// The body and the key of a referenced edge. A curve feature has a reference to its body.
fn edge_of<'a>(
    part: &'a EvaluatedPart,
    reference: &SurfacingGeometryRef,
) -> Option<(&'a NamedSolid, String)> {
    let SurfacingGeometryRef::ModelEdge {
        reference_key: Some(key),
        edge_index,
        ..
    } = reference
    else {
        return None;
    };
    let mut bodies = part.evaluation().ordered_body_slots();
    bodies.find_map(|(_, body)| Some((body, edge_in(part, body, (key, *edge_index))?)))
}

/// The key of an edge of `body`. `key` is that of the edge, or that of the body, which then has
/// the edge at `index`.
fn edge_in(
    part: &EvaluatedPart,
    body: &NamedSolid,
    (key, index): (&String, usize),
) -> Option<String> {
    let (scope, document) = (part.scope(), part.document_guid());
    let name = body.body_reference_key(scope, document).ok()?;
    if hex_key(name) == *key {
        return body.edge_wire_key_at(scope, document, index).ok();
    }
    let edge = body.resolve_edge_by_wire_key(scope, document, key);
    edge.is_ok().then(|| key.clone())
}

/// The referenced curve is an edge of a surface, thus it is not a curve of its own.
pub(super) fn bounds_a_face(part: &EvaluatedPart, reference: &SurfacingGeometryRef) -> bool {
    edge_of(part, reference).is_some_and(|(solid, edge)| !is_free(part, solid, &edge))
}

/// The faces that the edge bounds.
fn faces_at(part: &EvaluatedPart, solid: &NamedSolid, edge: &str) -> Vec<String> {
    let faces = solid.incident_face_keys_for_edge(part.scope(), part.document_guid(), edge);
    faces.unwrap_or_default()
}

/// The edge bounds no face.
fn is_free(part: &EvaluatedPart, solid: &NamedSolid, edge: &str) -> bool {
    faces_at(part, solid, edge).is_empty()
}

fn face_keys(part: &EvaluatedPart, solid: &NamedSolid) -> Vec<String> {
    let keys = solid.face_reference_keys(part.scope(), part.document_guid());
    keys.unwrap_or_default()
        .iter()
        .map(|key| hex_key(key))
        .collect()
}

/// The surface that a curve feature follows.
fn projection_target(doc: &PartDocument, curve: &SurfacingGeometryRef) -> Option<String> {
    let feature = doc.features().get(curve.bound_feature_id()?).ok()?;
    let PartFeatureDefinition::Surfacing(curve) = feature.definition() else {
        return None;
    };
    match curve.input_refs().body_refs.first()? {
        SurfacingGeometryRef::SurfaceBody { reference_key, .. } => reference_key.clone(),
        _ => None,
    }
}

fn is_on(surface: &NurbsSurfacePatch, curve: &NurbsCurve3D) -> bool {
    let (first, last) = curve.domain();
    let gap = |step: usize| {
        let at = curve.eval(first + (last - first) * step as f64 / PARTS as f64);
        let [u, v] = closest_point_on_patch(surface, at, None);
        vec3::dist(at, surface.eval(u, v))
    };
    (0..=PARTS).all(|step| gap(step) <= tolerances::PLANARITY_SEW_TOL)
}

impl CurveLine {
    fn push(&mut self, curve: ResolvedCurveInput, label: &str) -> Result<(), DomainError> {
        if !is_on(&self.host.patch, &curve.curve) {
            return Err(wire_err(label, "a curve on the surface of the first curve"));
        }
        self.curves.push(curve.curve);
        self.references.extend(curve.geom_ref);
        Ok(())
    }

    /// Add the curves on the same surface that continue the line at its two ends.
    fn add_chain(
        &mut self,
        (doc, eval): Part<'_>,
        request: &LineRequest<'_>,
    ) -> Result<(), DomainError> {
        let part = eval.evaluate(doc)?;
        let mut others = self.other_curves(&part, request.edges);
        for at_end in [true, false] {
            while let Some(index) = others.iter().position(|(_, it)| self.is_next(it, at_end)) {
                let item = entity(others.swap_remove(index).0);
                let next = resolve_curve_input(doc, eval, &item, &request.label)?;
                let place = if at_end { self.curves.len() } else { 0 };
                self.curves.insert(place, next.curve);
                self.references.splice(place..place, next.geom_ref);
            }
        }
        Ok(())
    }

    /// The curves on the surface of the line that are not in the line.
    fn other_curves(&self, part: &EvaluatedPart, edges: EdgeUse) -> Vec<(String, NurbsCurve3D)> {
        let known = self.references.iter().filter_map(|it| edge_of(part, it));
        let known: Vec<String> = known.map(|(_, key)| key).collect();
        let mut others = free_curves(part);
        if edges == EdgeUse::Taken {
            others.extend(self.edges_of_host(part));
        }
        others.retain(|(key, curve)| !known.contains(key) && is_on(&self.host.patch, curve));
        others
    }

    /// The edges that bound the surface of the line.
    fn edges_of_host(&self, part: &EvaluatedPart) -> Vec<(String, NurbsCurve3D)> {
        let Some(SurfacingGeometryRef::SurfaceBody {
            reference_key: Some(host),
            ..
        }) = &self.host.geom_ref
        else {
            return Vec::new();
        };
        let bodies = part.evaluation().ordered_body_slots();
        let edges = bodies.flat_map(|(_, body)| {
            edges_where(part, body, |edge| faces_at(part, body, edge).contains(host))
        });
        edges.collect()
    }

    /// The surfaces of the two lines are faces of one body.
    pub(super) fn is_in_body_of(&self, other: &Self, part: &EvaluatedPart) -> bool {
        let keys = [self, other].map(|line| match &line.host.geom_ref {
            Some(SurfacingGeometryRef::SurfaceBody { reference_key, .. }) => reference_key.clone(),
            _ => None,
        });
        let [Some(first), Some(second)] = keys else {
            return false;
        };
        let mut bodies = part.evaluation().ordered_body_slots();
        bodies.any(|(_, body)| {
            let faces = face_keys(part, body);
            first != second && faces.contains(&first) && faces.contains(&second)
        })
    }

    fn is_next(&self, curve: &NurbsCurve3D, at_end: bool) -> bool {
        let last = if at_end {
            self.curves.last()
        } else {
            self.curves.first()
        };
        last.is_some_and(|last| continues(last, curve))
    }
}

/// The free edges of the surface bodies and of the curve features. A solid has none.
pub(super) fn free_curves(part: &EvaluatedPart) -> Vec<(String, NurbsCurve3D)> {
    curves_of_bodies(part, |it| it.is_surface() || face_keys(part, it).is_empty())
}

/// The edges of the curve features only.
pub(super) fn curve_edges(part: &EvaluatedPart) -> Vec<(String, NurbsCurve3D)> {
    curves_of_bodies(part, |it| face_keys(part, it).is_empty())
}

fn curves_of_bodies(
    part: &EvaluatedPart,
    has_curves: impl Fn(&NamedSolid) -> bool,
) -> Vec<(String, NurbsCurve3D)> {
    let bodies = part.evaluation().ordered_body_slots();
    let bodies = bodies.map(|(_, body)| body);
    bodies
        .filter(|body| has_curves(body))
        .flat_map(|body| edges_where(part, body, |key| is_free(part, body, key)))
        .collect()
}

/// The edges of `body` with this condition, each with its key.
fn edges_where(
    part: &EvaluatedPart,
    body: &NamedSolid,
    is_used: impl Fn(&str) -> bool,
) -> Vec<(String, NurbsCurve3D)> {
    let (scope, document) = (part.scope(), part.document_guid());
    let keys = body.edge_reference_keys(scope, document);
    let keys = keys.unwrap_or_default();
    let keys = keys.iter().map(|key| hex_key(key));
    let used = keys.filter(|key| is_used(key));
    used.filter_map(|key| {
        let curve = edge_nurbs(body, (scope, document), &key)?;
        Some((key, curve))
    })
    .collect()
}

/// The two curves meet end to end and have one tangent there.
fn continues(line: &NurbsCurve3D, next: &NurbsCurve3D) -> bool {
    let limits = ClassAContinuityTolerances::default();
    let meets = |(at, out): ([f64; 3], [f64; 3]), (start, back): ([f64; 3], [f64; 3])| {
        let turn = vec3::norm(vec3::cross(out, back)).atan2(-vec3::dot(out, back));
        limits.passes_g0(vec3::dist(at, start) / CM_PER_MM) && limits.passes_g1(turn.to_degrees())
    };
    let starts = ends(next);
    ends(line)
        .into_iter()
        .any(|end| starts.iter().any(|start| meets(end, *start)))
}

/// The two end points, each with the direction away from the curve.
fn ends(curve: &NurbsCurve3D) -> Vec<([f64; 3], [f64; 3])> {
    let (first, last) = curve.domain();
    let end = |(at, sign): (f64, f64)| {
        let away = curve.unit_tangent(at)?.map(|part| sign * part);
        Some((curve.eval(at), away))
    };
    [(first, -1.0), (last, 1.0)]
        .into_iter()
        .filter_map(end)
        .collect()
}

/// Why `field` of a panel refuses `item` at once. A curve on no surface can never be the line. An
/// edge stays selected, and the request then tells the reason.
pub(in crate::features) fn refused_line_pick(
    (doc, eval): Part<'_>,
    spec: &PartSliceSpec,
    (field, item): (&'static str, &str),
) -> Option<String> {
    let values = InitialPanelValues::from([(field.to_owned(), sel_val(vec![item.to_owned()]))]);
    let part = eval.evaluate(doc).ok()?;
    let curves = PanelInput::new(doc, &part, spec, &values).curves(field);
    let item = serde_json::from_value(curves.ok()?.into_iter().next()?).ok()?;
    let curve = resolve_curve_input(doc, eval, &item, field).ok()?;
    match host_surface((doc, eval), &curve, (field, EdgeUse::Taken)).ok()? {
        Err(why @ Misplaced::Free) => Some(refusal(&why, field).to_string()),
        _ => None,
    }
}
