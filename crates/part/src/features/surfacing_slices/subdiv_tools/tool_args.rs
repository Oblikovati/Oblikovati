// SPDX-License-Identifier: GPL-2.0-only
//! The tool that the arguments of the kind `editSubdiv` describe (#4405).
use super::{
    super::source_args::SourceArgs,
    KIND,
    align_args::align_tool,
    panel::{EXTRUDE_DIRECTIONS, PROFILES, SMOOTH_MODES, WELDS},
    table::{SUBDIV_TOOLS, args_of},
    wire_add::keys as k,
};
use crate::{
    feature::surfacing_feature::{
        BridgeForm, BridgeProfile, CageCutPoint, CagePick, CageTool, CageToolUse,
    },
    features::{spec::prelude::*, wire_helpers::dto::eval_angle_expr_rad},
    surfacing::subd::{
        BevelWidth, CageExtrusion, CageSmoothing, EdgeBevel, EdgeInsertion, EdgePlane, HoleFill,
        VertexWeld,
    },
};
use oblikovati_api::wire::featureargs::CagePathPoint;
use serde_json::Value;

/// A contract sharpness of 10 is a sharp edge, for which the cage has the weight 1.
pub(super) const SHARPEST: f64 = 10.0;

/// The document that evaluates the lengths, and the arguments.
type ToolSource<'a> = (&'a PartDocument, &'a Value);

pub(super) fn list<T: serde::de::DeserializeOwned>(
    source: SourceArgs<'_>,
    key: &str,
) -> Result<Vec<T>, DomainError> {
    let given = source.args.get(key).cloned().unwrap_or_default();
    let label = format!("{} {given}", source.label(key));
    serde_json::from_value(given).map_err(|cause| wire_err(label, cause))
}

/// As [`list`], but no items when the request has no `key`.
fn optional_list<T: serde::de::DeserializeOwned>(
    source: SourceArgs<'_>,
    key: &str,
) -> Result<Vec<T>, DomainError> {
    match source.args.get(key).is_none_or(Value::is_null) {
        true => Ok(Vec::new()),
        false => list(source, key),
    }
}

/// The tool that the arguments describe.
pub(super) fn tool_of(args: ToolSource<'_>) -> Result<CageToolUse, DomainError> {
    let source = SourceArgs {
        args: args.1,
        kind: KIND,
    };
    let operation = source.choice(k::OPERATION, SUBDIV_TOOLS)?;
    source.only(&args_of(operation))?;
    let piece = source.args.get(k::PIECE).filter(|piece| !piece.is_null());
    Ok(CageToolUse {
        tool: operation_of(args.0, source, operation)?,
        picks_loops: source.switch(k::EDGE_LOOP, false)?,
        piece: piece.map(|_| source.count(k::PIECE, 0)).transpose()?,
    })
}

fn operation_of(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    name: &str,
) -> Result<CageTool, DomainError> {
    let picks = || list::<CagePick>(source, k::PICKS);
    Ok(match name {
        "delete" => CageTool::Delete { faces: picks()? },
        "extract" => CageTool::Extract { faces: picks()? },
        "extrude" => extrude(doc, source)?,
        "cut" => cut(source)?,
        "thicken" => thicken(doc, source)?,
        "smooth" => smooth(source, picks()?)?,
        "weld" | "bridge" => two_sided_tool(doc, source, name)?,
        "bevel" | "crease" | "fillHole" | "insertEdge" | "planarize" | "unweld" => {
            edge_tool((doc, source), name, picks()?)?
        }
        _ => align_tool((doc, source), name)?,
    })
}

fn thicken(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CageTool, DomainError> {
    Ok(CageTool::Thicken {
        thickness_cm: source.length(doc, k::DISTANCE)?,
        has_creases: source.switch(k::CREASE_EDGES, false)?,
    })
}

/// A tool that takes one group of edges.
fn edge_tool(
    (doc, source): (&PartDocument, SourceArgs<'_>),
    name: &str,
    edges: Vec<CagePick>,
) -> Result<CageTool, DomainError> {
    Ok(match name {
        "bevel" => {
            let bevel = bevel(doc, source)?;
            CageTool::Bevel { edges, bevel }
        }
        "crease" => CageTool::Crease {
            sharpness: sharpness(source)?,
            edges,
        },
        "fillHole" => fill_hole(source, edges)?,
        "insertEdge" => insert_edge((doc, source), edges)?,
        "planarize" => planarize(source, edges)?,
        _ => CageTool::Unweld { edges },
    })
}

fn sharpness(source: SourceArgs<'_>) -> Result<f64, DomainError> {
    let given = source.number(k::SHARPNESS, 1.0)?;
    match (0.0..=SHARPEST).contains(&given) {
        true => Ok(given / SHARPEST),
        false => Err(wire_err(
            format!("{} {given}", source.label(k::SHARPNESS)),
            format!("0 to {SHARPEST}"),
        )),
    }
}

/// A point names an edge of the first body, because a cut goes through one body.
fn cut(source: SourceArgs<'_>) -> Result<CageTool, DomainError> {
    let point = |point: CagePathPoint| {
        let edge = usize::try_from(point.edge);
        let edge = edge.map_err(|cause| wire_err(source.label(k::CUT_PATH), cause))?;
        Ok(CageCutPoint {
            edge: [0, edge],
            at: point.at,
        })
    };
    let path = list(source, k::CUT_PATH)?.into_iter().map(point);
    Ok(CageTool::Cut {
        path: path.collect::<Result<_, DomainError>>()?,
    })
}

fn extrude(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CageTool, DomainError> {
    Ok(CageTool::Extrude {
        faces: optional_list(source, k::PICKS)?,
        edges: optional_list(source, k::OTHER_PICKS)?,
        extrusion: CageExtrusion {
            distance_cm: source.length(doc, k::DISTANCE)?,
            direction: extrude_direction(source)?,
            together: source.switch(k::WELD_TOGETHER, true)?,
        },
        is_new_body: source.switch(k::AS_NEW_BODIES, false)?,
    })
}

/// A vector without a function for the direction type is refused.
fn extrude_direction(source: SourceArgs<'_>) -> Result<Option<[f64; 3]>, DomainError> {
    let direction = source.vector(k::DIRECTION)?;
    let kind = source.choice_or_first(k::DIRECTION_TYPE, EXTRUDE_DIRECTIONS)?;
    if (kind == "vector") == direction.is_some() {
        return Ok(direction);
    }
    let label = source.label(k::DIRECTION);
    Err(wire_err(
        format!("{label} {direction:?} with the type {kind:?}"),
        "a direction for the type \"vector\", and none for \"normal\"",
    ))
}

fn fill_hole(source: SourceArgs<'_>, edges: Vec<CagePick>) -> Result<CageTool, DomainError> {
    let fill = match source.switch(k::SINGLE_FACE, false)? {
        true => HoleFill::Single,
        false => HoleFill::Several,
    };
    Ok(CageTool::FillHole { edges, fill })
}

fn insert_edge(
    (doc, source): (&PartDocument, SourceArgs<'_>),
    edges: Vec<CagePick>,
) -> Result<CageTool, DomainError> {
    let insertion = insertion(doc, source)?;
    Ok(CageTool::InsertEdge { edges, insertion })
}

fn planarize(source: SourceArgs<'_>, edges: Vec<CagePick>) -> Result<CageTool, DomainError> {
    let plane = EdgePlane {
        normal: source.vector(k::NORMAL)?,
        is_adaptive: source.switch(k::ADAPTIVE, false)?,
        locks_ends: source.switch(k::LOCK_ENDS, true)?,
    };
    Ok(CageTool::Planarize { edges, plane })
}

fn smooth(source: SourceArgs<'_>, vertices: Vec<CagePick>) -> Result<CageTool, DomainError> {
    let mode = match source.choice_or_first(k::MODE, SMOOTH_MODES)? {
        "relax" => CageSmoothing::Relax,
        _ => CageSmoothing::Smooth,
    };
    Ok(CageTool::Smooth {
        vertices,
        mode,
        strength: source.number(k::STRENGTH, 0.1)?,
    })
}

/// The tools that change a complete form or connect two sides.
fn two_sided_tool(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    name: &str,
) -> Result<CageTool, DomainError> {
    let sides = [list(source, k::PICKS)?, list(source, k::OTHER_PICKS)?];
    if name == "weld" {
        let weld = weld(doc, source)?;
        return Ok(CageTool::Weld { sides, weld });
    }
    let rows = source.count(k::DIVISIONS, 1)?;
    let form = bridge_form(doc, source)?;
    Ok(match source.switch(k::BRIDGES_FACES, false)? {
        true => CageTool::BridgeFaces { sides, rows, form },
        false => CageTool::BridgeEdges { sides, rows, form },
    })
}

fn bridge_form(doc: &PartDocument, source: SourceArgs<'_>) -> Result<BridgeForm, DomainError> {
    let rotation = source.text(k::ROTATION).unwrap_or_default();
    let rotation = eval_angle_expr_rad(doc, rotation, &source.label(k::ROTATION), 0.0)?;
    let first = source.switch(k::FLIPS[0], false)?;
    Ok(BridgeForm {
        profile: bridge_profile(source)?,
        rotation_deg: rotation.to_degrees(),
        flips: [first, source.switch(k::FLIPS[1], false)?],
    })
}

/// A path gives the form of the bridge, thus it has no profile.
fn bridge_profile(source: SourceArgs<'_>) -> Result<BridgeProfile, DomainError> {
    let profile = source.choice_or_first(k::BRIDGE_PROFILE, PROFILES)?;
    let has_path = source.args.get(k::PATH).is_some_and(|path| !path.is_null());
    match (profile, has_path) {
        ("blend", true) => Err(wire_err(
            format!(
                "{} {profile:?} with a path",
                source.label(k::BRIDGE_PROFILE)
            ),
            "\"linear\", because the path gives the form",
        )),
        (_, true) => Ok(BridgeProfile::Path),
        ("blend", false) => Ok(BridgeProfile::Blend),
        _ => Ok(BridgeProfile::Linear),
    }
}

fn bevel(doc: &PartDocument, source: SourceArgs<'_>) -> Result<EdgeBevel, DomainError> {
    let width = match source.text(k::DISTANCE) {
        Some(_) => BevelWidth::DistanceCm(source.length(doc, k::DISTANCE)?),
        None => BevelWidth::Relative(source.number(k::SHARE, 0.25)?),
    };
    Ok(EdgeBevel {
        width,
        divisions: source.count(k::DIVISIONS, 1)?,
        crown: source.number(k::CROWN, 1.0)?,
    })
}

fn insertion(doc: &PartDocument, source: SourceArgs<'_>) -> Result<EdgeInsertion, DomainError> {
    let distance = source.text(k::DISTANCE);
    let distance = distance.map(|_| source.length(doc, k::DISTANCE));
    Ok(EdgeInsertion {
        location: source.number(k::SHARE, EdgeInsertion::MIDDLE.location)?,
        is_on_both_sides: source.switch(k::BOTH_SIDES, false)?,
        keeps_surface: source.switch(k::EDGE_FLOW, false)?,
        distance_cm: distance.transpose()?,
        crosses: source.switch(k::CROSSES, false)?,
        is_in_one_face: source.switch(k::ONE_FACE, false)?,
    })
}

fn weld(doc: &PartDocument, source: SourceArgs<'_>) -> Result<VertexWeld, DomainError> {
    Ok(match source.choice_or_first(k::MODE, WELDS)? {
        "midpoint" => VertexWeld::ToMiddle,
        "tolerance" => VertexWeld::Within {
            tolerance_cm: source.length(doc, k::TOLERANCE)?,
        },
        _ => VertexWeld::ToLast,
    })
}
