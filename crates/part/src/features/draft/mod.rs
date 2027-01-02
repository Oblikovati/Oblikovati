// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Draft` (alias `"DR"`) (#3918).

use crate::{
    eval::EvaluatedPart,
    feature::draft::{DraftAngleMode, DraftDefinition, DraftMode, DraftPartingTool, DraftRecipe},
    features::{
        field::{choice, picks},
        selection::{face_selection, find_body_by_key, parse_opt_unit_vec},
        spec::prelude::*,
    },
    kernel::NamedSolid,
    kernel::body_queries::hex_key,
    vec3::dot,
};

mod panel;
mod parting;
pub(crate) use panel::panel_request;

const NORMAL_DOT_MIN: f64 = crate::tolerances::DRAFT_NORMAL_ALIGN_DOT_MIN;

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

impl DraftEvalCtx<'_> {
    fn face_normal(&self, face: &[u8], key: &str) -> Result<[f64; 3], DomainError> {
        let body = find_body_by_key(self.ev, self.body, key)?;
        let plane = body.face_plane(self.ev.scope(), self.ev.document_guid(), face);
        Ok(plane.map_err(|cause| wire_err(key, cause))?.normal())
    }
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
    FieldBlueprint::Selector {
        id: "neutral_plane",
        label: "Fixed Face / Plane",
        kind: SelectorKind::WorkPlane,
        min_count: 1,
        max_count: Some(1),
    },
    picks(
        "parting_plane",
        "Parting Tool",
        SelectorKind::WorkPlane,
        0,
        Some(1),
    ),
    choice(
        "angle_mode",
        "Angle Mode",
        &["Absolute", "Relative"],
        "Absolute",
    ),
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
    syntax: "DRAFT (faces) (fixed face or plane) <angle>",
    prompt: "Select faces, the fixed face or plane, and enter draft angle",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: Some("angle"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: featureargs::Draft = deserialize_dto(v, featureargs::KIND_DRAFT)?;
    let evaluated = eval.evaluate(doc)?;
    let refs = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let picked = face_selection(&evaluated, refs, args.faces_geom.as_deref(), "draft")?;
    let recipe = build_draft_recipe(doc, &evaluated, (picked.body, picked.keys), &args, v)?;
    let def = DraftDefinition::from_recipe(recipe).map_err(|e| wire_err("draft", e))?;
    Ok((
        json_name(v, "Draft"),
        PartFeatureDefinition::Draft(Box::new(def)),
    ))
}

fn build_draft_recipe(
    doc: &PartDocument,
    ev: &EvaluatedPart,
    (body, faces): (Vec<u8>, Vec<Vec<u8>>),
    args: &featureargs::Draft,
    v: &Value,
) -> Result<DraftRecipe, DomainError> {
    let pull = parse_opt_unit_vec(args.pull_direction.as_deref(), "pullDirection")?;
    let ctx = DraftEvalCtx {
        ev,
        body: &body,
        faces: &faces,
    };
    let neutral = resolve_neutral_and_pull(doc, &ctx, &args.neutral_plane, pull)?;
    let neutral = parting::with_parting_plane(doc, &ctx, v, neutral)?;
    let angle = parse_draft_angle(doc, &args.angle, v)?;
    Ok(assemble_draft_recipe(body, faces, neutral, angle))
}

fn parse_draft_angle(
    doc: &PartDocument,
    raw: &str,
    v: &Value,
) -> Result<(f64, DraftAngleMode), DomainError> {
    let angle_deg = eval_angle_expr_rad(doc, raw, "angle", 5.0)?.to_degrees();
    let mode = match v["angleMode"].as_str() {
        Some("relative") => DraftAngleMode::Relative,
        _ => DraftAngleMode::Absolute,
    };
    Ok((angle_deg, mode))
}

fn assemble_draft_recipe(
    body: Vec<u8>,
    faces: Vec<Vec<u8>>,
    n: ResolvedNeutral,
    (angle_deg, angle_mode): (f64, DraftAngleMode),
) -> DraftRecipe {
    DraftRecipe {
        version: 1,
        body,
        mode: n.mode,
        pull_direction: n.pull_direction,
        parting_tool: n.parting_tool,
        faces,
        angle_deg,
        angle_mode,
        direction_flipped: n.direction_flipped,
        automatic_blending: false,
        tangent_propagation: true,
    }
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
    let normal = ctx.face_normal(&face, "neutralPlane")?;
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

fn angle_mode_label(mode: DraftAngleMode) -> &'static str {
    match mode {
        DraftAngleMode::Relative => "Relative",
        DraftAngleMode::Absolute => "Absolute",
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Draft(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let [fixed, parting] = parting::shown_planes(&r);
    let faces = r.faces.iter().map(|k| format!("face:{}", hex_key(k)));
    panel_map([
        ("faces", sel_val(faces.collect())),
        ("angle", expr_val(r.angle_deg, "deg")),
        ("neutral_plane", fixed),
        ("parting_plane", parting),
        ("angle_mode", choice_value(angle_mode_label(r.angle_mode))),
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
