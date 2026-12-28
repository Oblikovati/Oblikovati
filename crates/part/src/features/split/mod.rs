// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Split` (alias `"SPL"`) (#3918).

use crate::{
    feature::split::{SplitDefinition, SplitKeepSide, SplitMode, SplitTarget, SplitTool},
    features::spec::prelude::*,
    features::wire_helpers::origin_plane_ref,
    kernel::body_queries::hex_key,
};

mod panel;
mod wire_add;
pub(crate) use panel::panel_request;
pub(crate) use wire_add::{wire_add_faces, wire_add_solid};

const FIELDS: &[FieldBlueprint] = &[
    FieldBlueprint::Selector {
        id: "target",
        label: "Body / Faces",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: None,
    },
    FieldBlueprint::Selector {
        id: "tool",
        label: "Cutting Plane / Sketch Curve",
        kind: SelectorKind::AnyEntity,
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
    id: "input",
    title: "Input Geometry",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Split",
    label: "Split",
    alias: "SPL",
    primary_word: "SPLITPART",
    aliases: &["SP"],
    syntax: "SPLITPART (body or faces) (plane or curve) [SplitFace|SplitSolid] [Both|SideA|SideB]",
    prompt: "Select target solid or faces, and the cutting plane",
    options: &["SplitFace", "SplitSolid", "Both", "SideA", "SideB"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
});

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

fn split_keep_label(side: SplitKeepSide) -> &'static str {
    match side {
        SplitKeepSide::Both => "Both",
        SplitKeepSide::SideA => "SideA",
        SplitKeepSide::SideB => "SideB",
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Split(d) = def else {
        return InitialPanelValues::new();
    };
    let r = d.recipe();
    let mode = match r.mode {
        SplitMode::Faces => "SplitFace",
        SplitMode::Solid => "SplitSolid",
    };
    panel_map([
        ("target", sel_val(target_tags(&r.target))),
        ("tool", sel_val(vec![tool_tag(&r.tool)])),
        ("mode", PanelValue::Choice(mode.into())),
        (
            "keep_side",
            PanelValue::Choice(split_keep_label(r.keep_side).into()),
        ),
    ])
}

fn target_tags(target: &SplitTarget) -> Vec<String> {
    match target {
        SplitTarget::Solid { body } | SplitTarget::AllFaces { body } => vec![hex_key(body)],
        SplitTarget::Faces { faces, .. } => {
            let faces = faces.iter();
            faces.map(|key| format!("face:{}", hex_key(key))).collect()
        }
    }
}

fn tool_tag(tool: &SplitTool) -> String {
    match tool {
        SplitTool::OriginPlane(plane) => origin_plane_ref(*plane).into(),
        SplitTool::WorkPlane(id) => format!("plane/{}", id.0),
        SplitTool::SketchCurve { sketch, entity } => {
            format!("sketch:{}/entity/{}", sketch.0, entity.0)
        }
    }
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
