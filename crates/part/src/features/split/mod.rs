// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Split` (alias `"SPL"`) (#3918).

use crate::{
    feature::split::{
        SplitDefinition, SplitKeepSide, SplitMode, SplitRecipe, SplitTarget, SplitTool,
    },
    features::spec::prelude::*,
};
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "target",
        label: "Body / Faces",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: Some(1),
    },
    FieldBlueprint::Choice {
        id: "mode",
        label: "Method",
        options: &["SplitFace", "SplitSolid"],
        default_selected: "SplitSolid",
        radio: true,
    },
    FieldBlueprint::Choice {
        id: "keep_side",
        label: "Keep Side",
        options: &["Both", "SideA", "SideB"],
        default_selected: "Both",
        radio: true,
    },
];

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "split",
    title: "Split",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Split",
    label: "Split",
    alias: "SPL",
    primary_word: "SPLITPART",
    aliases: &["SP"],
    syntax: "SPLITPART (body) [SplitFace|SplitSolid] [Both|SideA|SideB]",
    prompt: "Select splitting tool and target solid or faces",
    options: &["SplitFace", "SplitSolid", "Both", "SideA", "SideB"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
});

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    force_solid: bool,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let recipe = if force_solid {
        build_split_solid_recipe(doc, eval, v)?
    } else {
        build_split_faces_recipe(doc, eval, v)?
    };
    let def = SplitDefinition::from_recipe(recipe).map_err(|e| wire_err("split", e))?;
    Ok((
        json_name(v, "Split"),
        PartFeatureDefinition::Split(Box::new(def)),
    ))
}

fn build_split_solid_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<SplitRecipe, DomainError> {
    let args: featureargs::SplitSolid = deserialize_dto(v, featureargs::KIND_SPLIT_SOLID)?;
    let body = resolve_solid_target_body(doc, eval, v, "splitSolid body")?;
    let mode = parse_split_type(&args.type_)?;
    let tool = parse_split_solid_tool(doc, &args)?;
    let keep_side = parse_keep_side(&args.keep)?;
    Ok(SplitRecipe {
        version: 1,
        mode,
        tool,
        target: build_split_target(mode, body, Vec::new()),
        keep_side,
    })
}

fn build_split_faces_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<SplitRecipe, DomainError> {
    let args: featureargs::Split = deserialize_dto(v, featureargs::KIND_SPLIT)?;
    let faces = decode_wire_refs(args.face_refs.as_deref(), "faceRefs")?;
    let evaluated = eval.evaluate(doc)?;
    let body = match faces.first() {
        Some(first) => owner_body_for_face(&evaluated, first, "faceRefs")?,
        None => primary_solid_body_key(&evaluated, "split body")?,
    };
    Ok(SplitRecipe {
        version: 1,
        mode: SplitMode::Faces,
        tool: SplitTool::OriginPlane(crate::feature::hole::HoleOriginPlane::Xy),
        target: build_split_target(SplitMode::Faces, body, faces),
        keep_side: SplitKeepSide::Both,
    })
}

fn build_split_target(mode: SplitMode, body: Vec<u8>, faces: Vec<Vec<u8>>) -> SplitTarget {
    match mode {
        SplitMode::Solid => SplitTarget::Solid { body },
        SplitMode::Faces if faces.is_empty() => SplitTarget::AllFaces { body },
        SplitMode::Faces => SplitTarget::Faces { body, faces },
    }
}

fn parse_split_type(raw: &str) -> Result<SplitMode, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "solid" | "splitsolid" | "trimsolid" => Ok(SplitMode::Solid),
        "faces" | "face" | "splitface" => Ok(SplitMode::Faces),
        other => Err(wire_err(
            format!("splitSolid type {other:?}"),
            "splitSolid, trimSolid, or splitFace",
        )),
    }
}

fn parse_split_solid_tool(
    doc: &PartDocument,
    args: &featureargs::SplitSolid,
) -> Result<SplitTool, DomainError> {
    match args.tool.trim().to_ascii_lowercase().as_str() {
        "" | "workplane" => {
            let wp = u64::try_from(args.work_plane_index)
                .map_err(|_| wire_err("workPlaneIndex", "non-negative work plane index"))?;
            Ok(SplitTool::WorkPlane(resolve_work_plane_id(
                doc,
                wp,
                "workPlaneIndex",
            )?))
        }
        "path" => parse_split_path_tool(doc, args),
        other => Err(wire_err(
            format!("splitSolid tool {other:?}"),
            "workPlane or path",
        )),
    }
}

fn parse_split_path_tool(
    doc: &PartDocument,
    args: &featureargs::SplitSolid,
) -> Result<SplitTool, DomainError> {
    let sk = u64::try_from(args.sketch_index)
        .map_err(|_| wire_err("sketchIndex", "non-negative sketch index"))?;
    let ent = u64::try_from(args.profile_index)
        .map_err(|_| wire_err("profileIndex", "non-negative curve entity id"))?;
    Ok(SplitTool::SketchCurve {
        sketch: crate::features::wire_helpers::sketch_at_index(doc, sk)?,
        entity: SketchEntityId(ent),
    })
}

fn parse_keep_side(raw: &str) -> Result<SplitKeepSide, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "both" => Ok(SplitKeepSide::Both),
        "sidea" | "side_a" | "a" | "positive" => Ok(SplitKeepSide::SideA),
        "sideb" | "side_b" | "b" | "negative" => Ok(SplitKeepSide::SideB),
        other => Err(wire_err(
            format!("split keep {other:?}"),
            "both, positive, negative, sideA, or sideB",
        )),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _params: &ParameterSheet) -> InitialPanelValues {
    let PartFeatureDefinition::Split(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mode = match r.mode {
        SplitMode::Faces => "SplitFace",
        SplitMode::Solid => "SplitSolid",
    };
    let keep = match r.keep_side {
        SplitKeepSide::Both => "Both",
        SplitKeepSide::SideA => "SideA",
        SplitKeepSide::SideB => "SideB",
    };
    panel_map([
        ("target", sel_val(vec!["body:target".into()])),
        ("mode", PanelValue::Choice(mode.into())),
        ("keep_side", PanelValue::Choice(keep.into())),
    ])
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Split(d) = def else {
        return Vec::new();
    };
    let code = match d.recipe().keep_side {
        SplitKeepSide::Both => 0.0,
        SplitKeepSide::SideA => 1.0,
        SplitKeepSide::SideB => 2.0,
    };
    vec![scalar_int(0, "Keep Side", code)]
}

fn apply_edit(
    _doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    def: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Split(d) = def else {
        return Err(wire_err("edit split", "Split definition"));
    };
    let mut recipe = d.recipe().clone();
    if let Some(keep_side) = parse_edit_keep_side(req)? {
        recipe.keep_side = keep_side;
    }
    let updated = SplitDefinition::from_recipe(recipe).map_err(|e| wire_err("edit split", e))?;
    Ok(PartFeatureDefinition::Split(Box::new(updated)))
}

fn parse_edit_keep_side(req: &EditFeatureArgs) -> Result<Option<SplitKeepSide>, DomainError> {
    if let Some(raw) = req.args.0.as_ref() {
        let patch: featureargs::SplitSolid = deserialize_dto(raw, featureargs::KIND_SPLIT_SOLID)?;
        if !patch.keep.trim().is_empty() {
            return parse_keep_side(&patch.keep).map(Some);
        }
    }
    Ok(scalar_f64_at(req, 0).map(|code| match code.round() as i64 {
        1 => SplitKeepSide::SideA,
        2 => SplitKeepSide::SideB,
        _ => SplitKeepSide::Both,
    }))
}
