// SPDX-License-Identifier: GPL-2.0-only
//! The contact line of a symmetric fillet: curves on one surface, which they also name (#4405).
use super::CONTACT_CURVES;
use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, edge_nurbs},
    },
    features::{
        panel_input::PanelInput,
        spec::{InitialPanelValues, sel_val},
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
use oblikovati_api::wire::featureargs::{
    KIND_SYMMETRIC_FILLET, SurfacingEntityRef, SymmetricFillet,
};
use oblikovati_foundation::DomainError;

/// The number of parts of a curve in the test that it is on a surface.
const PARTS: usize = 16;
const CM_PER_MM: f64 = 0.1;

type Part<'a> = (&'a mut PartDocument, &'a mut PartEvaluationService);

/// The curves in the order of the line, their references, and the surface that has them.
pub(super) struct ContactInput {
    pub(super) curves: Vec<NurbsCurve3D>,
    pub(super) references: Vec<SurfacingGeometryRef>,
    pub(super) host: ResolvedSurfaceInput,
}

/// Why a selected curve cannot be a contact line.
enum Misplaced {
    /// It is on no surface.
    Free,
    /// It is an edge of a surface, thus the fillet would have no place on it.
    Boundary,
}

pub(super) fn contact_input(
    (doc, eval): Part<'_>,
    request: &SymmetricFillet,
) -> Result<ContactInput, DomainError> {
    let given = request.contact_curves.as_deref().unwrap_or_default();
    let label = format!("{KIND_SYMMETRIC_FILLET}.{CONTACT_CURVES}");
    let first = given.first();
    let first = first.ok_or_else(|| wire_err(&label, "one or more curves on a surface"))?;
    let mut line = first_curve((doc, eval), first, &format!("{label}[0]"))?;
    for (index, item) in given.iter().enumerate().skip(1) {
        let label = format!("{label}[{index}]");
        line.push(resolve_curve_input(doc, eval, item, &label)?, &label)?;
    }
    if request.chain_select {
        line.add_chain((doc, eval))?;
    }
    Ok(line)
}

fn first_curve(
    (doc, eval): Part<'_>,
    item: &SurfacingEntityRef,
    label: &str,
) -> Result<ContactInput, DomainError> {
    let curve = resolve_curve_input(doc, eval, item, label)?;
    let host = host_surface((doc, eval), &curve, label)?;
    let host = host.map_err(|why| refusal(&why, label))?;
    Ok(ContactInput {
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
    };
    wire_err(label, expected)
}

/// The surface that has `curve`. Such a curve is a free edge in the body of its surface, or the
/// projection that another feature made on a surface.
fn host_surface(
    (doc, eval): Part<'_>,
    curve: &ResolvedCurveInput,
    label: &str,
) -> Result<Result<ResolvedSurfaceInput, Misplaced>, DomainError> {
    let part = eval.evaluate(doc)?;
    let reference = curve.geom_ref.as_ref();
    let Some((solid, edge)) = reference.and_then(|it| edge_of(&part, it)) else {
        return Ok(Err(Misplaced::Free));
    };
    if !is_free(&part, solid, &edge) {
        return Ok(Err(Misplaced::Boundary));
    }
    let target = reference.and_then(|it| projection_target(doc, it));
    let keys = face_keys(&part, solid).into_iter().chain(target);
    let found = surface_under((doc, eval), keys, &curve.curve, label)?;
    Ok(found.ok_or(Misplaced::Free))
}

/// The first of the faces `keys` that has `curve` on its surface.
fn surface_under(
    (doc, eval): Part<'_>,
    keys: impl Iterator<Item = String>,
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
pub(in crate::features::surfacing_slices) fn bounds_a_face(
    part: &EvaluatedPart,
    reference: &SurfacingGeometryRef,
) -> bool {
    edge_of(part, reference).is_some_and(|(solid, edge)| !is_free(part, solid, &edge))
}

/// The edge bounds no face.
fn is_free(part: &EvaluatedPart, solid: &NamedSolid, edge: &str) -> bool {
    let faces = solid.incident_face_keys_for_edge(part.scope(), part.document_guid(), edge);
    faces.is_ok_and(|faces| faces.is_empty())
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

impl ContactInput {
    fn push(&mut self, curve: ResolvedCurveInput, label: &str) -> Result<(), DomainError> {
        if !is_on(&self.host.patch, &curve.curve) {
            return Err(wire_err(label, "a curve on the surface of the first curve"));
        }
        self.curves.push(curve.curve);
        self.references.extend(curve.geom_ref);
        Ok(())
    }

    /// Add the curves on the same surface that continue the line at its two ends.
    fn add_chain(&mut self, (doc, eval): Part<'_>) -> Result<(), DomainError> {
        let part = eval.evaluate(doc)?;
        let known = self.references.iter().filter_map(|it| edge_of(&part, it));
        let known: Vec<String> = known.map(|(_, key)| key).collect();
        let mut others = free_curves(&part);
        others.retain(|(key, curve)| !known.contains(key) && is_on(&self.host.patch, curve));
        for at_end in [true, false] {
            while let Some(index) = others.iter().position(|(_, it)| self.is_next(it, at_end)) {
                let item = entity(others.swap_remove(index).0);
                let next = resolve_curve_input(doc, eval, &item, CONTACT_CURVES)?;
                let place = if at_end { self.curves.len() } else { 0 };
                self.curves.insert(place, next.curve);
                self.references.splice(place..place, next.geom_ref);
            }
        }
        Ok(())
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
pub(in crate::features::surfacing_slices) fn free_curves(
    part: &EvaluatedPart,
) -> Vec<(String, NurbsCurve3D)> {
    curves_of_bodies(part, |it| it.is_surface() || face_keys(part, it).is_empty())
}

/// The edges of the curve features only.
pub(in crate::features::surfacing_slices) fn curve_edges(
    part: &EvaluatedPart,
) -> Vec<(String, NurbsCurve3D)> {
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
        .flat_map(|body| free_curves_of(part, body))
        .collect()
}

fn free_curves_of(part: &EvaluatedPart, body: &NamedSolid) -> Vec<(String, NurbsCurve3D)> {
    let (scope, document) = (part.scope(), part.document_guid());
    let keys = body.edge_reference_keys(scope, document);
    let keys = keys.unwrap_or_default();
    let keys = keys.iter().map(|key| hex_key(key));
    let free = keys.filter(|key| is_free(part, body, key));
    free.filter_map(|key| {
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

/// Why the first set refuses `item` at once. A curve on no surface can never be a contact line. An
/// edge stays selected, and the request then tells the reason.
pub(crate) fn refused_pick(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    item: &str,
) -> Option<String> {
    let values =
        InitialPanelValues::from([(CONTACT_CURVES.to_owned(), sel_val(vec![item.to_owned()]))]);
    let part = eval.evaluate(doc).ok()?;
    let curves = PanelInput::new(doc, &part, &super::SYMMETRIC_FILLET_SPEC, &values)
        .curves(CONTACT_CURVES)
        .ok()?;
    let item = serde_json::from_value(curves.into_iter().next()?).ok()?;
    let curve = resolve_curve_input(doc, eval, &item, CONTACT_CURVES).ok()?;
    match host_surface((doc, eval), &curve, CONTACT_CURVES).ok()? {
        Err(why @ Misplaced::Free) => Some(refusal(&why, CONTACT_CURVES).to_string()),
        _ => None,
    }
}
