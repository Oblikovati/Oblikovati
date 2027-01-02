// SPDX-License-Identifier: GPL-2.0-only
//! The panel fields of the subdivision tools that follow other geometry or a direction (#4405).
use super::{
    super::freeform_edits::parts::CagePart,
    panel::{
        ALIGNED_PARTS, CURVE_PROJECTIONS, DISTRIBUTIONS, PROFILES, SURFACE_PROJECTIONS, fields as f,
    },
    request::{cage_of, direction_in},
    wire_add::keys as k,
};
use crate::{
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::subd::SubdCage,
};
use oblikovati_api::wire::featureargs::CagePathPoint;
use serde_json::{Value, json};

/// Add the argument of `field`. False for a field of another group.
pub(super) fn add_target_field(
    args: &mut Value,
    field: &'static str,
    input: &mut PanelInput<'_>,
) -> Result<bool, DomainError> {
    let (key, value) = match field {
        f::CURVE => (k::ALIGN_TARGET, input.curves(field)?.remove(0)),
        f::SURFACE => {
            let surface = input.surfaces(field)?.remove(0);
            (k::ALIGN_TARGET, json!({ "referenceKey": surface }))
        }
        f::ALIGN => (k::ALIGN, json!(input.choice_as(field, ALIGNED_PARTS)?)),
        f::APPROXIMATION => (k::APPROXIMATION, json!(degree(input)?)),
        f::SEAM_TOLERANCE => (k::TOLERANCE, json!(input.expression(field)?)),
        _ => return add_follow_field(args, field, input),
    };
    args[key] = value;
    Ok(true)
}

/// The fields that tell how a row follows its target.
fn add_follow_field(
    args: &mut Value,
    field: &'static str,
    input: &mut PanelInput<'_>,
) -> Result<bool, DomainError> {
    match field {
        f::CURVE_PROJECTION => add_curve_projection(args, input)?,
        f::SURFACE_PROJECTION => {
            args[k::PROJECTION] = json!(input.choice_as(field, SURFACE_PROJECTIONS)?);
        }
        f::DISTRIBUTION => add_distribution(args, input)?,
        f::MODIFY_RANGE => add_range(args, input)?,
        // The toggle above reads both ends.
        f::RANGE_START | f::RANGE_END => {}
        f::SYMMETRY_PLANE => add_plane(args, input)?,
        _ => return add_form_field(args, field, input),
    }
    Ok(true)
}

/// The fields of a bridge and of an extrusion.
fn add_form_field(
    args: &mut Value,
    field: &'static str,
    input: &mut PanelInput<'_>,
) -> Result<bool, DomainError> {
    let (key, value) = match field {
        f::ROTATION => (k::ROTATION, json!(input.expression(field)?)),
        f::FLIP_1 => (k::FLIPS[0], json!(input.toggle(field)?)),
        f::FLIP_2 => (k::FLIPS[1], json!(input.toggle(field)?)),
        f::PROFILE => (k::BRIDGE_PROFILE, json!(input.choice_as(field, PROFILES)?)),
        f::WELD_TOGETHER => (k::WELD_TOGETHER, json!(input.toggle(field)?)),
        f::AS_NEW_BODIES => (k::AS_NEW_BODIES, json!(input.toggle(field)?)),
        _ => return add_optional_field(args, field, input),
    };
    args[key] = value;
    Ok(true)
}

/// The fields that can be empty, or that have no effect for a normal direction.
fn add_optional_field(
    args: &mut Value,
    field: &'static str,
    input: &mut PanelInput<'_>,
) -> Result<bool, DomainError> {
    match field {
        f::PATH if !input.picks(field)?.is_empty() => {
            args[k::PATH] = input.curves(field)?.remove(0);
        }
        f::DIRECTION_TYPE => add_direction(args, input)?,
        // The type above reads both directions.
        f::PATH | f::DIRECTION_AXIS | f::DIRECTION_VECTOR => {}
        _ => return Ok(false),
    }
    Ok(true)
}

fn degree(input: &mut PanelInput<'_>) -> Result<u32, DomainError> {
    match input.choice(f::APPROXIMATION)?.as_str() {
        "Degree 2" => Ok(2),
        "Degree 3" => Ok(3),
        _ => Err(input.refuse(f::APPROXIMATION, "Degree 2 or Degree 3")),
    }
}

fn add_curve_projection(args: &mut Value, input: &mut PanelInput<'_>) -> Result<(), DomainError> {
    let name = input.choice_as(f::CURVE_PROJECTION, CURVE_PROJECTIONS)?;
    args[k::PROJECTION] = json!(name);
    if name == "view" {
        args[k::DIRECTION] = json!(direction_in(
            input,
            [f::VIEW, f::CURVE_PROJECTION],
            "a view with a direction"
        )?);
    }
    Ok(())
}

/// The field is disabled when each vertex goes to its nearest point.
fn add_distribution(args: &mut Value, input: &mut PanelInput<'_>) -> Result<(), DomainError> {
    let name = input.choice_as(f::DISTRIBUTION, DISTRIBUTIONS)?;
    if args[k::PROJECTION] != "closest" {
        args[k::DISTRIBUTION] = json!(name);
    }
    Ok(())
}

fn add_range(args: &mut Value, input: &mut PanelInput<'_>) -> Result<(), DomainError> {
    if input.toggle(f::MODIFY_RANGE)? {
        args[k::RANGE[0]] = json!(input.number(f::RANGE_START)?);
        args[k::RANGE[1]] = json!(input.number(f::RANGE_END)?);
    }
    Ok(())
}

fn add_plane(args: &mut Value, input: &mut PanelInput<'_>) -> Result<(), DomainError> {
    if !input.picks(f::SYMMETRY_PLANE)?.is_empty() {
        args[k::PLANE] = json!(input.work_plane_ref(f::SYMMETRY_PLANE)?);
    }
    Ok(())
}

fn add_direction(args: &mut Value, input: &mut PanelInput<'_>) -> Result<(), DomainError> {
    let direction = match input.choice(f::DIRECTION_TYPE)?.as_str() {
        "Normal" => return Ok(()),
        "Global" => match input.choice(f::DIRECTION_AXIS)?.as_str() {
            "X" => [1.0, 0.0, 0.0],
            "Y" => [0.0, 1.0, 0.0],
            _ => [0.0, 0.0, 1.0],
        },
        // An edit without a new axis keeps the direction of the feature.
        _ if input.picks(f::DIRECTION_VECTOR)?.is_empty() => {
            direction_in(input, [f::DIRECTION_KEPT, f::DIRECTION_VECTOR], "an axis")?
        }
        _ => input.axis(f::DIRECTION_VECTOR)?.direction,
    };
    args[k::DIRECTION_TYPE] = json!("vector");
    args[k::DIRECTION] = json!(direction);
    Ok(())
}

/// The body and the places of a cut: `freeform/<feature>/edge/<number>@<share>`, where the middle
/// of the edge needs no share, or a vertex.
pub(super) fn cut_path(
    input: &mut PanelInput<'_>,
) -> Result<(u64, Vec<CagePathPoint>), DomainError> {
    let picked = input.required_picks(f::CUT_POINTS)?;
    let places: Option<Vec<_>> = picked.iter().map(|item| cut_place(item)).collect();
    let body = places.as_ref().map_or(0, |places| places[0].0);
    let places = places.filter(|places| places.iter().all(|place| place.0 == body));
    let expected = "freeform/<feature>/edge/<number>@<0 to 1> or vertices, all of one body";
    let places = places.ok_or_else(|| input.refuse(f::CUT_POINTS, expected))?;
    let cage = cage_of(input, body)?;
    let points = places
        .into_iter()
        .map(|(_, place)| path_point(&cage, place));
    let points: Option<Vec<_>> = points.collect();
    let points = points.ok_or_else(|| input.refuse(f::CUT_POINTS, "vertices of the body"))?;
    Ok((body, points))
}

fn path_point(cage: &SubdCage, place: CutPlace) -> Option<CagePathPoint> {
    let (edge, at) = match place {
        CutPlace::Edge(edge, at) => (edge, at),
        CutPlace::Vertex(vertex) => edge_at(cage, vertex)?,
    };
    let edge = i64::try_from(edge).ok()?;
    Some(CagePathPoint { edge, at })
}

enum CutPlace {
    Edge(usize, f64),
    Vertex(usize),
}

fn cut_place(item: &str) -> Option<(u64, CutPlace)> {
    if let Some((body, vertex)) = CagePart::Vertex.read(item) {
        return Some((body, CutPlace::Vertex(vertex)));
    }
    let (edge, share) = item.split_once('@').unwrap_or((item, "0.5"));
    let (body, edge) = CagePart::Edge.read(edge)?;
    Some((body, CutPlace::Edge(edge, share.parse().ok()?)))
}

/// The first edge that starts or ends at a vertex, and the share of the vertex on it.
fn edge_at(cage: &SubdCage, vertex: usize) -> Option<(usize, f64)> {
    let edges = cage.numbered_edges();
    let edge = edges.iter().position(|edge| edge.contains(&vertex))?;
    let share = if edges[edge][0] == vertex { 0.0 } else { 1.0 };
    Some((edge, share))
}
