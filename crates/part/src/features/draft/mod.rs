// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Draft` (alias `"DR"`) (#3918).

use crate::{
    eval::EvaluatedPart,
    feature::draft::{DraftAngleMode, DraftDefinition, DraftMode, DraftPartingTool, DraftRecipe},
    features::spec::prelude::*,
    kernel::NamedSolid,
    vec3::dot,
};
use std::collections::BTreeSet;

const RAY_OFFSET_CM: f64 = crate::tolerances::DRAFT_RAY_OFFSET_CM;
const HIT_TOL_CM: f64 = crate::tolerances::PICK_HIT_TOL_CM;
const CENTER_TOL_CM: f64 = crate::tolerances::DRAFT_CENTER_MATCH_TOL_CM;
const NORMAL_DOT_MIN: f64 = crate::tolerances::DRAFT_NORMAL_ALIGN_DOT_MIN;

type BodyFaceKey = (Vec<u8>, Vec<u8>);
type AlignedFacePair = (Vec<Vec<u8>>, Vec<Vec<u8>>);

struct ResolvedNeutral {
    mode: DraftMode,
    pull_direction: Vec<u8>,
    parting_tool: Option<DraftPartingTool>,
    direction_flipped: bool,
}

struct DraftEvalCtx<'a> {
    ev: &'a EvaluatedPart,
    body: &'a [u8],
    faces: &'a [Vec<u8>],
}

#[derive(Clone, Copy)]
struct FaceQuery<'a> {
    pt: Option<[f64; 3]>,
    norm: Option<[f64; 3]>,
    label: &'a str,
}

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "faces",
        label: "Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::PositiveQuantity {
        id: "angle",
        label: "Draft Angle",
        dimension: Dimension::Angle,
        default_expr: "5 deg",
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Draft Type",
        options: &["FixedEdge", "FixedPlane", "PartingTool"],
        default_selected: "FixedEdge",
        radio: true,
    },
    FieldBlueprint::Toggle {
        id: "flip",
        label: "Flip Pull Direction",
        default_checked: false,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "draft",
    title: "Draft",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Draft",
    label: "Draft",
    alias: "DR",
    primary_word: "DRAFT",
    aliases: &["TAPER"],
    syntax: "DRAFT (faces) <angle> [FixedEdge|FixedPlane|PartingTool]",
    prompt: "Select faces to draft and enter draft angle",
    options: &["FixedEdge", "FixedPlane", "PartingTool"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: Some("angle"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: featureargs::Draft = deserialize_dto(v, featureargs::KIND_DRAFT)?;
    let evaluated = eval.evaluate(doc)?;
    let (body, faces) = resolve_draft_faces(&evaluated, &args)?;
    let recipe = build_draft_recipe(doc, &evaluated, body, faces, &args)?;
    let def = DraftDefinition::from_recipe(recipe).map_err(|e| wire_err("draft", e))?;
    Ok((
        json_name(v, "Draft"),
        PartFeatureDefinition::Draft(Box::new(def)),
    ))
}

fn build_draft_recipe(
    doc: &PartDocument,
    ev: &EvaluatedPart,
    body: Vec<u8>,
    faces: Vec<Vec<u8>>,
    args: &featureargs::Draft,
) -> Result<DraftRecipe, DomainError> {
    let pull = parse_opt_unit_vec(args.pull_direction.as_deref(), "pullDirection")?;
    let ctx = DraftEvalCtx {
        ev,
        body: &body,
        faces: &faces,
    };
    let neutral = resolve_neutral_and_pull(doc, &ctx, &args.neutral_plane, pull)?;
    let angle_deg = eval_angle_expr_rad(doc, &args.angle, "angle", 5.0)?.to_degrees();
    Ok(assemble_draft_recipe(body, faces, neutral, angle_deg))
}

fn assemble_draft_recipe(
    body: Vec<u8>,
    faces: Vec<Vec<u8>>,
    n: ResolvedNeutral,
    angle_deg: f64,
) -> DraftRecipe {
    DraftRecipe {
        version: 1,
        body,
        mode: n.mode,
        pull_direction: n.pull_direction,
        parting_tool: n.parting_tool,
        faces,
        angle_deg,
        angle_mode: DraftAngleMode::Absolute,
        direction_flipped: n.direction_flipped,
        automatic_blending: false,
        tangent_propagation: true,
    }
}

fn resolve_draft_faces(
    ev: &EvaluatedPart,
    args: &featureargs::Draft,
) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    if args.face_refs.as_deref().is_some_and(|r| !r.is_empty()) {
        let faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
        let body = owner_body_for_face(ev, &faces[0], "faceRefs")?;
        return Ok((body, faces));
    }
    if let Some(geoms) = args.faces_geom.as_deref().filter(|g| !g.is_empty()) {
        return resolve_faces_geom(ev, geoms);
    }
    Err(wire_err("faceRefs", "faceRefs key or facesGeom selector"))
}

fn resolve_faces_geom(
    ev: &EvaluatedPart,
    geoms: &[featureargs::GeomFaceSel],
) -> Result<(Vec<u8>, Vec<Vec<u8>>), DomainError> {
    let mut target_body: Option<Vec<u8>> = None;
    let mut faces = Vec::with_capacity(geoms.len());
    for (idx, sel) in geoms.iter().enumerate() {
        let (body, face) = resolve_single_geom_face(ev, sel, idx)?;
        if target_body.as_ref().is_some_and(|b| b != &body) {
            return Err(wire_err(format!("facesGeom[{idx}]"), "same solid body"));
        }
        target_body.get_or_insert(body);
        faces.push(face);
    }
    Ok((target_body.unwrap_or_default(), faces))
}

fn resolve_single_geom_face(
    ev: &EvaluatedPart,
    sel: &featureargs::GeomFaceSel,
    idx: usize,
) -> Result<BodyFaceKey, DomainError> {
    let label = format!("facesGeom[{idx}]");
    let query = parse_face_query(sel, &label)?;
    let matches = collect_geom_matches(ev, query)?;
    let [(body, face)] = matches.as_slice() else {
        let msg = format!("1 matching face, found {}", matches.len());
        return Err(wire_err(label, msg));
    };
    Ok((body.clone(), face.clone()))
}

fn parse_face_query<'a>(
    sel: &featureargs::GeomFaceSel,
    label: &'a str,
) -> Result<FaceQuery<'a>, DomainError> {
    let pt = sel
        .centroid
        .as_deref()
        .filter(|v| !v.is_empty())
        .map(|v| vec3_from(Some(v), [0.0; 3]).map_err(|_| wire_err(label, "3 finite coords")))
        .transpose()?;
    let norm = parse_opt_unit_vec(sel.normal.as_deref(), label)?;
    if pt.is_none() && norm.is_none() {
        return Err(wire_err(label, "centroid and/or normal"));
    }
    Ok(FaceQuery { pt, norm, label })
}

fn collect_geom_matches(
    ev: &EvaluatedPart,
    q: FaceQuery<'_>,
) -> Result<Vec<BodyFaceKey>, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let (mut out, mut seen) = (Vec::new(), BTreeSet::new());
    for body in ev.evaluation().ordered_bodies() {
        let bk = body
            .body_reference_key(scope, guid)
            .map(<[u8]>::to_vec)
            .map_err(|e| wire_err(q.label, e))?;
        for face in match_body_faces(ev, body, q)? {
            if seen.insert((bk.clone(), face.clone())) {
                out.push((bk.clone(), face));
            }
        }
    }
    Ok(out)
}

fn match_body_faces(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    q: FaceQuery<'_>,
) -> Result<Vec<Vec<u8>>, DomainError> {
    if let Some(p) = q.pt {
        let hits = ray_probe_faces(ev, body, p, q)?;
        if !hits.is_empty() {
            return Ok(hits);
        }
    }
    let keys = body
        .face_reference_keys(ev.scope(), ev.document_guid())
        .map_err(|e| wire_err(q.label, e))?;
    Ok(keys
        .into_iter()
        .filter(|k| face_matches_criteria(ev, body, k, q))
        .collect())
}

fn ray_probe_faces(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    pt: [f64; 3],
    q: FaceQuery<'_>,
) -> Result<Vec<Vec<u8>>, DomainError> {
    const AXES: &[[f64; 3]] = &[[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    let (mut out, mut seen) = (Vec::new(), BTreeSet::new());
    for &dir in q.norm.as_ref().map_or(AXES, std::slice::from_ref) {
        let orig = std::array::from_fn(|i| pt[i] - dir[i] * RAY_OFFSET_CM);
        let hits = body
            .face_hits_on_line(ev.scope(), ev.document_guid(), [orig, dir])
            .map_err(|e| wire_err(q.label, e))?;
        let valid = hits
            .into_iter()
            .filter(|(k, d)| is_ray_hit_ok(ev, body, k, *d, q.norm));
        out.extend(valid.filter_map(|(k, _)| seen.insert(k.clone()).then_some(k)));
    }
    Ok(out)
}

fn face_matches_criteria(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    key: &[u8],
    q: FaceQuery<'_>,
) -> bool {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let norm_match = q.norm.is_none_or(|n| {
        body.face_plane(scope, guid, key)
            .is_ok_and(|p| dot(p.normal(), n) >= NORMAL_DOT_MIN)
    });
    let pt_match = q.pt.is_none_or(|c| {
        body.face_bounds_center(scope, guid, key).is_ok_and(|b| {
            crate::vec3::norm([b[0] - c[0], b[1] - c[1], b[2] - c[2]]) <= CENTER_TOL_CM
        })
    });
    norm_match && pt_match
}

fn is_ray_hit_ok(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    key: &[u8],
    dist: f64,
    req: Option<[f64; 3]>,
) -> bool {
    (dist - RAY_OFFSET_CM).abs() <= HIT_TOL_CM
        && req.is_none_or(|n| {
            body.face_plane(ev.scope(), ev.document_guid(), key)
                .map_or(true, |p| dot(p.normal(), n) >= NORMAL_DOT_MIN)
        })
}

fn resolve_neutral_and_pull(
    doc: &PartDocument,
    ctx: &DraftEvalCtx<'_>,
    raw: &str,
    pull: Option<[f64; 3]>,
) -> Result<ResolvedNeutral, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        let dir = pull.ok_or_else(|| wire_err("neutralPlane", "plane, face, or pullDirection"))?;
        let (face, flipped) = resolve_pull_face_by_vector(ctx, dir)?;
        return Ok(neutral_result(face, None, flipped));
    }
    if let Ok(resolved) = resolve_origin_or_work_plane(doc, trimmed, "neutralPlane") {
        return align_plane_neutral(ctx, resolved, pull);
    }
    let face = decode_wire_ref(trimmed, "neutralPlane")
        .map_err(|_| wire_err(format!("neutralPlane {trimmed:?}"), "plane or face key"))?;
    align_face_neutral(ctx, face, pull)
}

fn align_plane_neutral(
    ctx: &DraftEvalCtx<'_>,
    resolved: ResolvedPlaneRef,
    pull: Option<[f64; 3]>,
) -> Result<ResolvedNeutral, DomainError> {
    let (tool, normal) = match resolved {
        ResolvedPlaneRef::Origin(o) => (DraftPartingTool::OriginPlane(o), o.frame().1),
        ResolvedPlaneRef::WorkPlane(id) => (
            DraftPartingTool::WorkPlane(id),
            ctx.ev.datum_plane(id)?.normal(),
        ),
    };
    align_with_pull(ctx, Vec::new(), Some(tool), normal, pull)
}

fn align_face_neutral(
    ctx: &DraftEvalCtx<'_>,
    face: Vec<u8>,
    pull: Option<[f64; 3]>,
) -> Result<ResolvedNeutral, DomainError> {
    let body = find_body_by_key(ctx.ev, ctx.body, "neutralPlane")?;
    let normal = body
        .face_plane(ctx.ev.scope(), ctx.ev.document_guid(), &face)
        .map_err(|e| wire_err("neutralPlane", e))?
        .normal();
    align_with_pull(ctx, face, None, normal, pull)
}

fn align_with_pull(
    ctx: &DraftEvalCtx<'_>,
    face_pull: Vec<u8>,
    tool: Option<DraftPartingTool>,
    normal: [f64; 3],
    pull: Option<[f64; 3]>,
) -> Result<ResolvedNeutral, DomainError> {
    let Some(dir) = pull else {
        return Ok(neutral_result(face_pull, tool, false));
    };
    let align = dot(normal, dir);
    if align.abs() >= NORMAL_DOT_MIN {
        return Ok(neutral_result(face_pull, tool, align < 0.0));
    }
    let (pull_face, flipped) = resolve_pull_face_by_vector(ctx, dir)?;
    let parting = tool.or(Some(DraftPartingTool::Face(face_pull)));
    Ok(neutral_result(pull_face, parting, flipped))
}

fn neutral_result(
    pull_direction: Vec<u8>,
    parting_tool: Option<DraftPartingTool>,
    direction_flipped: bool,
) -> ResolvedNeutral {
    let mode = if parting_tool.is_some() {
        DraftMode::FixedPlane
    } else {
        DraftMode::FixedEdge
    };
    ResolvedNeutral {
        mode,
        pull_direction,
        parting_tool,
        direction_flipped,
    }
}

fn resolve_pull_face_by_vector(
    ctx: &DraftEvalCtx<'_>,
    dir: [f64; 3],
) -> Result<(Vec<u8>, bool), DomainError> {
    let body = find_body_by_key(ctx.ev, ctx.body, "pullDirection")?;
    let (pos, neg) = aligned_planar_faces(ctx, body, dir)?;
    match (pos.as_slice(), neg.as_slice()) {
        ([key], _) => Ok((key.clone(), false)),
        ([], [key]) => Ok((key.clone(), true)),
        _ => {
            let msg = format!("1 aligned face ({} +dir, {} -dir)", pos.len(), neg.len());
            Err(wire_err(format!("pullDirection {dir:?}"), msg))
        }
    }
}

fn aligned_planar_faces(
    ctx: &DraftEvalCtx<'_>,
    body: &NamedSolid,
    dir: [f64; 3],
) -> Result<AlignedFacePair, DomainError> {
    let (sc, gd) = (ctx.ev.scope(), ctx.ev.document_guid());
    let keys = body
        .face_reference_keys(sc, gd)
        .map_err(|e| wire_err("pullDirection", e))?;
    let (mut pos, mut neg) = (Vec::new(), Vec::new());
    for k in keys.into_iter().filter(|k| !ctx.faces.contains(k)) {
        match body.face_plane(sc, gd, &k).map(|p| dot(p.normal(), dir)) {
            Ok(a) if a >= NORMAL_DOT_MIN => pos.push(k),
            Ok(a) if a <= -NORMAL_DOT_MIN => neg.push(k),
            _ => {}
        }
    }
    Ok((pos, neg))
}

fn find_body_by_key<'a>(
    ev: &'a EvaluatedPart,
    body_key: &[u8],
    label: &str,
) -> Result<&'a NamedSolid, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    for body in ev.evaluation().ordered_bodies() {
        let key = body
            .body_reference_key(scope, guid)
            .map_err(|e| wire_err(label, e))?;
        if key == body_key {
            return Ok(body);
        }
    }
    Err(wire_err(label, "evaluated body matching drafted faces"))
}

fn parse_opt_unit_vec(raw: Option<&[f64]>, label: &str) -> Result<Option<[f64; 3]>, DomainError> {
    let Some(vec) = raw.filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    let dir =
        vec3_from(Some(vec), [0.0, 0.0, 1.0]).map_err(|_| wire_err(label, "non-zero 3D vector"))?;
    let norm = crate::vec3::norm(dir);
    if !norm.is_finite() || norm <= crate::tolerances::DIRECTION_TOL {
        return Err(wire_err(label, "non-zero finite 3D vector"));
    }
    Ok(Some([dir[0] / norm, dir[1] / norm, dir[2] / norm]))
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Draft(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mode = match r.mode {
        DraftMode::FixedEdge => "FixedEdge",
        DraftMode::FixedPlane => "FixedPlane",
        DraftMode::PartingTool => "PartingTool",
    };
    panel_map([
        ("faces", sel_val(vec![format!("{} face(s)", r.faces.len())])),
        ("angle", expr_val(r.angle_deg, "deg")),
        ("mode", PanelValue::Choice(mode.into())),
        ("flip", PanelValue::Toggle(r.direction_flipped)),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Draft(d) = def else {
        return Vec::new();
    };
    vec![scalar(0, "Draft Angle", "deg", d.recipe().angle_deg)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Draft(d) = def else {
        return Err(wire_err("edit draft", "Draft definition"));
    };
    let mut recipe = d.recipe().clone();
    recipe.angle_deg = first_scalar_f64(req)?;
    let updated = DraftDefinition::from_recipe(recipe).map_err(|e| wire_err("edit draft", e))?;
    Ok(PartFeatureDefinition::Draft(Box::new(updated)))
}
