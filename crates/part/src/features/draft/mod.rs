// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Draft` (alias `"DR"`) (#3918).

use crate::{
    feature::draft::{DraftAngleMode, DraftDefinition, DraftMode, DraftPartingTool, DraftRecipe},
    features::spec::prelude::*,
};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "faces",
        label: "Faces",
        kind: SelectorKind::Face,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Quantity {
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
    require_positive_primary: false,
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
    let faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let first_face = faces
        .first()
        .ok_or_else(|| wire_err("faceRefs", "at least one face reference key"))?;
    let evaluated = eval.evaluate(doc)?;
    let body = owner_body_for_face(&evaluated, first_face, "faceRefs")?;
    let recipe = build_draft_recipe(doc, body, faces, &args)?;
    let def = DraftDefinition::from_recipe(recipe).map_err(|e| wire_err("draft", e))?;
    Ok((
        json_name(v, "Draft"),
        PartFeatureDefinition::Draft(Box::new(def)),
    ))
}

fn build_draft_recipe(
    doc: &PartDocument,
    body: Vec<u8>,
    faces: Vec<Vec<u8>>,
    args: &featureargs::Draft,
) -> Result<DraftRecipe, DomainError> {
    let (mode, pull_direction, parting_tool) = parse_neutral_plane(doc, &args.neutral_plane)?;
    let angle_deg = eval_angle_expr_rad(doc, &args.angle, "angle", 5.0)?.to_degrees();
    validate_pull_vector(args.pull_direction.as_deref())?;
    Ok(DraftRecipe {
        version: 1,
        body,
        mode,
        pull_direction,
        parting_tool,
        faces,
        angle_deg,
        angle_mode: DraftAngleMode::Absolute,
        direction_flipped: false,
        automatic_blending: false,
        tangent_propagation: true,
    })
}

fn parse_neutral_plane(
    doc: &PartDocument,
    raw: &str,
) -> Result<(DraftMode, Vec<u8>, Option<DraftPartingTool>), DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(wire_err(
            "neutralPlane",
            "planar face reference key, work plane, or origin plane",
        ));
    }
    if let Ok(resolved) = resolve_origin_or_work_plane(doc, trimmed, "neutralPlane") {
        let tool = match resolved {
            ResolvedPlaneRef::Origin(origin) => DraftPartingTool::OriginPlane(origin),
            ResolvedPlaneRef::WorkPlane(id) => DraftPartingTool::WorkPlane(id),
        };
        return Ok((DraftMode::FixedPlane, Vec::new(), Some(tool)));
    }
    let face_key = decode_wire_ref(trimmed, "neutralPlane").map_err(|_| {
        wire_err(
            format!("neutralPlane {trimmed:?}"),
            "origin plane, existing work plane, or planar face reference key",
        )
    })?;
    Ok((DraftMode::FixedEdge, face_key, None))
}

fn validate_pull_vector(raw: Option<&[f64]>) -> Result<(), DomainError> {
    let Some(vec) = raw.filter(|v| !v.is_empty()) else {
        return Ok(());
    };
    let dir = vec3_from(Some(vec), [0.0, 0.0, 1.0])?;
    let norm = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !norm.is_finite() || norm <= crate::tolerances::DIRECTION_TOL {
        return Err(wire_err("pullDirection", "non-zero finite 3D vector"));
    }
    Ok(())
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
