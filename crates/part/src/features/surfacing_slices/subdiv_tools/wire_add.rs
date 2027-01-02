// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of the kind `editSubdiv` (#4405).
use super::{
    super::{
        curve_input::followed_curves,
        source_args::{SourceArgs, finalize_from_sources, selected_body},
        symmetry_align::symmetry_plane,
    },
    KIND,
    tool_args::{list, tool_of},
};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            BridgeForm, BridgeProfile, CageEdit, CageTool, CurveEditRecipe, SurfacingEvalOptions,
            SurfacingInputRefs,
        },
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{live_sources, surface_reference},
    },
};
use oblikovati_api::wire::featureargs::{EditSubdiv, SurfacingEntityRef};
use serde_json::Value;

/// The names of the arguments in the contract type [`EditSubdiv`].
pub(super) mod keys {
    pub const OPERATION: &str = "operation";
    pub const BODIES: &str = "bodies";
    /// Pairs of a body and a part of its cage, both from 0.
    pub const PICKS: &str = "picks";
    /// The second side. For `extrude`, `picks` are faces and these are edges of the border.
    pub const OTHER_PICKS: &str = "otherPicks";
    pub const KEEP_ORIGINAL: &str = "keepOriginal";
    pub const EDGE_LOOP: &str = "edgeLoop";
    pub const PIECE: &str = "piece";
    pub const DISTANCE: &str = "distance";
    pub const SHARE: &str = "share";
    pub const DIVISIONS: &str = "divisions";
    pub const CROWN: &str = "crown";
    pub const BRIDGES_FACES: &str = "bridgesFaces";
    pub const ROTATION: &str = "rotation";
    pub const FLIPS: [&str; 2] = ["flip1", "flip2"];
    pub const BRIDGE_PROFILE: &str = "bridgeProfile";
    pub const PATH: &str = "path";
    pub const SHARPNESS: &str = "sharpness";
    pub const CUT_PATH: &str = "cutPath";
    pub const DIRECTION_TYPE: &str = "directionType";
    pub const DIRECTION: &str = "direction";
    pub const WELD_TOGETHER: &str = "weldTogether";
    pub const AS_NEW_BODIES: &str = "edgesAsNewBodies";
    pub const SINGLE_FACE: &str = "singleFace";
    pub const BOTH_SIDES: &str = "bothSides";
    pub const EDGE_FLOW: &str = "edgeFlow";
    pub const CROSSES: &str = "crosses";
    pub const ONE_FACE: &str = "oneFace";
    pub const NORMAL: &str = "normal";
    pub const ADAPTIVE: &str = "adaptive";
    pub const LOCK_ENDS: &str = "lockEnds";
    pub const MODE: &str = "mode";
    pub const STRENGTH: &str = "strength";
    pub const CREASE_EDGES: &str = "creaseEdges";
    pub const TOLERANCE: &str = "tolerance";
    pub const ALIGN_TARGET: &str = "alignTarget";
    pub const ALIGN: &str = "align";
    pub const APPROXIMATION: &str = "approximation";
    pub const PROJECTION: &str = "projection";
    pub const DISTRIBUTION: &str = "distribution";
    pub const RANGE: [&str; 2] = ["rangeStart", "rangeEnd"];
    pub const PLANE: &str = "plane";
}
use keys as k;

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &[
        k::OPERATION,
        k::DISTANCE,
        k::ROTATION,
        k::BRIDGE_PROFILE,
        k::DIRECTION_TYPE,
        k::MODE,
        k::TOLERANCE,
        k::ALIGN,
        k::PROJECTION,
        k::DISTRIBUTION,
        k::PLANE,
    ],
    integer: &[k::DIVISIONS, k::PIECE, k::APPROXIMATION],
    number: &[
        k::SHARE,
        k::CROWN,
        k::SHARPNESS,
        k::STRENGTH,
        k::RANGE[0],
        k::RANGE[1],
    ],
    boolean: &[
        k::KEEP_ORIGINAL,
        k::EDGE_LOOP,
        k::BRIDGES_FACES,
        k::FLIPS[0],
        k::FLIPS[1],
        k::WELD_TOGETHER,
        k::AS_NEW_BODIES,
        k::SINGLE_FACE,
        k::BOTH_SIDES,
        k::EDGE_FLOW,
        k::CROSSES,
        k::ONE_FACE,
        k::ADAPTIVE,
        k::LOCK_ENDS,
        k::CREASE_EDGES,
    ],
    list: &[
        k::BODIES,
        k::PICKS,
        k::OTHER_PICKS,
        k::CUT_PATH,
        k::DIRECTION,
        k::NORMAL,
    ],
    object: &[k::PATH, k::ALIGN_TARGET],
    ..NO_ARGS
};

/// Change subdivision bodies. The result takes the place of all of them, or it is a new body.
pub(crate) fn add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs { args, kind: KIND };
    let request = serde_json::from_value::<EditSubdiv>(args.clone());
    let request = request.map_err(|cause| wire_err(KIND, cause))?;
    let applied = tool_of((doc, args))?;
    let keeps = request.keep_original || makes_own_body(&applied.tool);
    let refs = references((doc, eval), (source, &request), &applied.tool)?;
    let sources = live_sources(doc, eval)?;
    let edit = CageEdit::Tool { applied };
    let made = edit.operation(&sources, &refs, doc.first_rolled_back());
    let made = made.map_err(|cause| wire_err(KIND, cause))?;
    let recipe = Some(CurveEditRecipe::CageEdit { edit });
    let opts = (recipe, SurfacingEvalOptions::default());
    let (name, made) = finalize_from_sources((doc, eval), KIND, made, refs, opts)?;
    Ok((name, with_source(made, keeps)))
}

/// The result has only new faces, thus the source is still necessary.
const fn makes_own_body(tool: &CageTool) -> bool {
    matches!(
        tool,
        CageTool::Extrude {
            is_new_body: true,
            ..
        }
    )
}

fn with_source(made: PartFeatureDefinition, keeps: bool) -> PartFeatureDefinition {
    match made {
        PartFeatureDefinition::Surfacing(made) => {
            PartFeatureDefinition::Surfacing(Box::new(made.with_kept_source(keeps)))
        }
        other => other,
    }
}

/// The bodies, and the curve, the surface, or the plane that the tool follows.
fn references(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    (source, request): (SourceArgs<'_>, &EditSubdiv),
    tool: &CageTool,
) -> Result<SurfacingInputRefs, DomainError> {
    let mut refs = target_references((doc, eval), (source, request), tool)?;
    let label = source.label(k::BODIES);
    for name in list::<String>(source, k::BODIES)? {
        let body = surface_reference(doc, eval, &selected_body(&name), &label)?;
        refs.body_refs.push(body);
    }
    Ok(refs)
}

fn target_references(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    (source, request): (SourceArgs<'_>, &EditSubdiv),
    tool: &CageTool,
) -> Result<SurfacingInputRefs, DomainError> {
    if let Some(key) = curve_argument(tool) {
        return Ok(followed_curves(doc, eval, source, (key, &[]))?.1);
    }
    let mut refs = SurfacingInputRefs::default();
    if matches!(tool, CageTool::AlignToSurface { .. }) {
        let given: SurfacingEntityRef =
            request.align_target.as_deref().cloned().unwrap_or_default();
        let label = source.label(k::ALIGN_TARGET);
        refs.face_refs
            .push(surface_reference(doc, eval, &given, &label)?);
    } else if matches!(tool, CageTool::SymmetryAlign { .. }) {
        refs.face_refs.push(symmetry_plane(doc, source, k::PLANE)?);
    }
    Ok(refs)
}

/// The argument with the curve that the tool follows.
fn curve_argument(tool: &CageTool) -> Option<&'static str> {
    match tool {
        CageTool::AlignToCurve { .. } => Some(k::ALIGN_TARGET),
        CageTool::BridgeEdges { form, .. } | CageTool::BridgeFaces { form, .. } => {
            has_path(*form).then_some(k::PATH)
        }
        _ => None,
    }
}

fn has_path(form: BridgeForm) -> bool {
    form.profile == BridgeProfile::Path
}
