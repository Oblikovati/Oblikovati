// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of the kind `editSubdiv` (#4405).
use super::{
    super::source_args::{SourceArgs, finalize_from_sources, selected_body},
    KIND,
    panel::{SMOOTH_MODES, WELDS},
    table::SUBDIV_TOOLS,
};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            CageEdit, CagePick, CageTool, CageToolUse, CurveEditRecipe, SurfacingEvalOptions,
            SurfacingInputRefs,
        },
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        wire_surfacing_refs::{live_sources, surface_reference},
    },
    surfacing::subd::{
        BevelWidth, CageSmoothing, EdgeBevel, EdgeInsertion, EdgePlane, HoleFill, VertexWeld,
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;

/// The names of the arguments.
pub(super) mod keys {
    pub const OPERATION: &str = "operation";
    pub const BODIES: &str = "bodies";
    /// Pairs of a body and a part of its cage, both from 0.
    pub const PICKS: &str = "picks";
    pub const OTHER_PICKS: &str = "otherPicks";
    pub const DISTANCE: &str = "distance";
    pub const TOLERANCE: &str = "tolerance";
    pub const MODE: &str = "mode";
    pub const SHARE: &str = "share";
    pub const DIVISIONS: &str = "divisions";
    pub const PIECE: &str = "piece";
    pub const CROWN: &str = "crown";
    pub const SHARPNESS: &str = "sharpness";
    pub const STRENGTH: &str = "strength";
    pub const NORMAL: &str = "normal";
    pub const BRIDGES_FACES: &str = "bridgesFaces";
    pub const EDGE_LOOP: &str = "edgeLoop";
    pub const ONE_FACE: &str = "oneFace";
    pub const EDGE_FLOW: &str = "edgeFlow";
    pub const CROSSES: &str = "crosses";
    pub const BOTH_SIDES: &str = "bothSides";
    pub const SINGLE_FACE: &str = "singleFace";
    pub const ADAPTIVE: &str = "adaptive";
    pub const LOCK_ENDS: &str = "lockEnds";
    pub const CREASE_EDGES: &str = "creaseEdges";
    pub const KEEP_ORIGINAL: &str = "keepOriginal";
}
use keys as k;

pub(crate) const ARGS: ArgTable = ArgTable {
    limited: &[
        ("rotation", &["0", "0 deg"]),
        ("flip1", &["false"]),
        ("flip2", &["false"]),
        ("bridgeProfile", &["linear"]),
        ("path", &[]),
        ("cutPath", &[]),
        ("directionType", &["normal"]),
        ("direction", &[]),
        ("weldTogether", &["true"]),
        ("edgesAsNewBodies", &["false"]),
        ("alignTarget", &[]),
        ("align", &["controlCage"]),
        ("approximation", &["0"]),
        ("projection", &["closest"]),
        ("distribution", &["parameter"]),
        ("rangeStart", &["0"]),
        ("rangeEnd", &["1"]),
        ("plane", &[]),
    ],
    ..ArgTable::of(fields_of::<featureargs::EditSubdiv>)
};

/// The document that evaluates the lengths, and the arguments.
type ToolSource<'a> = (&'a PartDocument, &'a Value);

/// Change subdivision bodies. The result takes the place of all of them, or it is a new body.
pub(crate) fn add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs { args, kind: KIND };
    let applied = tool_of((doc, args))?;
    let refs = source_bodies((doc, eval), source)?;
    let sources = live_sources(doc, eval)?;
    let edit = CageEdit::Tool { applied };
    let made = edit.operation(&sources, &refs.body_refs, doc.first_rolled_back());
    let made = made.map_err(|cause| wire_err(KIND, cause))?;
    let recipe = Some(CurveEditRecipe::CageEdit { edit });
    let opts = (recipe, SurfacingEvalOptions::default());
    let (name, made) = finalize_from_sources((doc, eval), KIND, made, refs, opts)?;
    let keeps = source.switch(k::KEEP_ORIGINAL, false)?;
    Ok((name, with_source(made, keeps)))
}

fn with_source(made: PartFeatureDefinition, keeps: bool) -> PartFeatureDefinition {
    match made {
        PartFeatureDefinition::Surfacing(made) => {
            PartFeatureDefinition::Surfacing(Box::new(made.with_kept_source(keeps)))
        }
        other => other,
    }
}

fn list<T: serde::de::DeserializeOwned>(
    source: SourceArgs<'_>,
    key: &str,
) -> Result<Vec<T>, DomainError> {
    let given = source.args.get(key).cloned().unwrap_or_default();
    let label = format!("{} {given}", source.label(key));
    serde_json::from_value(given).map_err(|cause| wire_err(label, cause))
}

/// The tool that the arguments describe.
pub(super) fn tool_of(args: ToolSource<'_>) -> Result<CageToolUse, DomainError> {
    let source = SourceArgs {
        args: args.1,
        kind: KIND,
    };
    let piece = source.args.get(k::PIECE).filter(|piece| !piece.is_null());
    Ok(CageToolUse {
        tool: operation_of(args.0, source)?,
        picks_loops: source.switch(k::EDGE_LOOP, false)?,
        piece: piece.map(|_| source.count(k::PIECE, 0)).transpose()?,
    })
}

fn source_bodies(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    source: SourceArgs<'_>,
) -> Result<SurfacingInputRefs, DomainError> {
    let mut refs = SurfacingInputRefs::default();
    let label = source.label(k::BODIES);
    for name in list::<String>(source, k::BODIES)? {
        let body = surface_reference(doc, eval, &selected_body(&name), &label)?;
        refs.body_refs.push(body);
    }
    Ok(refs)
}

fn operation_of(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CageTool, DomainError> {
    let name = source.choice(k::OPERATION, SUBDIV_TOOLS)?;
    let picks = || list::<CagePick>(source, k::PICKS);
    Ok(match name {
        "delete" => CageTool::Delete { faces: picks()? },
        "extract" => CageTool::Extract { faces: picks()? },
        "extrude" => CageTool::Extrude {
            faces: picks()?,
            distance_cm: source.length(doc, k::DISTANCE)?,
        },
        "thicken" => CageTool::Thicken {
            thickness_cm: source.length(doc, k::DISTANCE)?,
            has_creases: source.switch(k::CREASE_EDGES, false)?,
        },
        "smooth" => smooth(source, picks()?)?,
        "weld" | "bridge" => two_sided_tool(doc, source, name)?,
        _ => edge_tool((doc, source), name, picks()?)?,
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
            sharpness: source.number(k::SHARPNESS, 1.0)?,
            edges,
        },
        "fillHole" => fill_hole(source, edges)?,
        "insertEdge" => insert_edge((doc, source), edges)?,
        "planarize" => planarize(source, edges)?,
        _ => CageTool::Unweld { edges },
    })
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
    Ok(match source.switch(k::BRIDGES_FACES, false)? {
        true => CageTool::BridgeFaces { sides, rows },
        false => CageTool::BridgeEdges { sides, rows },
    })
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
