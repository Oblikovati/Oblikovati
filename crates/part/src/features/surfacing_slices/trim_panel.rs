// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the surface trim as API arguments (#4308, #4405).
use super::panel_parts::{
    choice, operation, quantity, shown_choice, shown_reference, shown_surfaces, surfaces,
};
use crate::{
    feature::surfacing_feature::{
        SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingOperation, ToolReferences,
        TrimRegions, surface_and_trim,
    },
    features::{
        field::picks,
        list_field::{StepSpec, Steps},
        panel_input::{PanelInput, PanelRequest, point_text},
        spec::prelude::*,
        wire_surfacing_refs::resolve_surface_in,
        wire_trim_regions::ACTIONS,
    },
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{RegionPin, TrimKeepRegion},
    },
};
use oblikovati_api::wire::{featureargs::KIND_TRIM, featureargs::SurfacingEntityRef};
use serde_json::{Value, json};

const KEEP: &[(&str, &str)] = &[
    ("KeepInside", "keepInside"),
    ("KeepOutside", "keepOutside"),
    ("Divide", "divide"),
];
pub(super) const KEEP_OPTS: &[&str] = &["KeepInside", "KeepOutside", "Divide"];

/// The points of each action, in the sequence of [`ACTIONS`].
const POINTS: [&str; 3] = [
    SelectorKind::SURFACE_POINTS,
    "surface_points_discard",
    "surface_points_divide",
];

/// A later stage can have more than one cutting tool.
const MORE_TOOLS: &str = "moreTools";

const STAGES: StepSpec = StepSpec {
    add_label: "Add Trim Stage",
    fields: &[
        "tool", MORE_TOOLS, "trimMode", POINTS[0], POINTS[1], POINTS[2],
    ],
    titles: ["Trim Stage", "Regions"],
    summary: stage_summary,
    is_optional: false,
    lists_one: false,
};

pub(super) const TRIM_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_trim",
    title: "Trim Surface",
    collapsed: false,
    fields: &[
        surfaces("Target Surface", 1, 1),
        FieldBlueprint::Steps {
            id: "stages",
            spec: &STAGES,
        },
        picks(
            "tool",
            "Cutting Plane, Edge, or Curve",
            SelectorKind::AnyEntity,
            1,
            Some(1),
        ),
        picks(
            MORE_TOOLS,
            "More Cutting Tools",
            SelectorKind::AnyEntity,
            0,
            None,
        ),
        choice("trimMode", "Keep Region", KEEP_OPTS, "KeepInside"),
        picks(
            POINTS[0],
            "Points in Regions to Keep",
            SelectorKind::Vertex,
            0,
            None,
        ),
        picks(
            POINTS[1],
            "Points in Regions to Discard",
            SelectorKind::Vertex,
            0,
            None,
        ),
        picks(
            POINTS[2],
            "Points in Regions to Divide",
            SelectorKind::Vertex,
            0,
            None,
        ),
        quantity(
            "limitProjection",
            "Limit Projection",
            Dimension::Length,
            "0 mm",
        ),
    ],
}];

fn stage_summary(values: &InitialPanelValues) -> [String; 2] {
    let items = |id: &str| match values.get(id) {
        Some(PanelValue::Selection(items)) => items.len(),
        _ => 0,
    };
    let tool = match items("tool") + items(MORE_TOOLS) {
        1 => "1 cutting tool".to_owned(),
        count => format!("{count} cutting tools"),
    };
    let counts = POINTS.iter().zip(ACTIONS).filter(|(id, _)| items(id) > 0);
    let counts = counts.map(|(id, (_, action))| format!("{} {action}", items(id)));
    let regions = counts.collect::<Vec<_>>().join(", ");
    [tool, regions]
}

pub(super) fn trim_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let targets = input.surfaces("surfaces")?;
    let [target] = targets.as_slice() else {
        return Err(input.refuse("surfaces", "one surface"));
    };
    let limit = input.expression("limitProjection")?;
    let mut args = trim_stages(input, target)?;
    args["targetFaceKey"] = json!(target);
    args["limitProjection"] = json!(limit);
    Ok(PanelRequest::feature(KIND_TRIM, args))
}

fn trim_stages(input: &mut PanelInput<'_>, target: &str) -> Result<Value, DomainError> {
    let stages = input.steps("stages", &STAGES);
    let mut stages = stages.iter().map(|stage| input.with_values(stage));
    let mut args = match stages.next() {
        Some(mut first) => first_stage(&mut first, target)?,
        None => return Err(input.refuse("stages", "one trim stage or more")),
    };
    let later = stages.map(|mut stage| later_stage(&mut stage, target));
    let later = later.collect::<Result<Vec<_>, _>>()?;
    if !later.is_empty() {
        args["stages"] = json!(later);
    }
    Ok(args)
}

fn first_stage(input: &mut PanelInput<'_>, target: &str) -> Result<Value, DomainError> {
    let mut args = cutting_tool(input)?;
    if !input.picks(MORE_TOOLS)?.is_empty() {
        return Err(input.refuse(MORE_TOOLS, "no selection for the first trim stage"));
    }
    let pins = region_pins(input, target)?;
    match pins.is_empty() {
        true => args["trimMode"] = json!(input.choice_as("trimMode", KEEP)?),
        false => args["regionPins"] = json!(pins),
    }
    Ok(args)
}

fn later_stage(input: &mut PanelInput<'_>, target: &str) -> Result<Value, DomainError> {
    let pins = region_pins(input, target)?;
    if pins.is_empty() {
        return Err(input.refuse(POINTS[0], "a point in a region for each later trim stage"));
    }
    let mut tools = input.required_picks("tool")?;
    tools.extend(input.picks(MORE_TOOLS)?);
    let tools = tools.iter().map(|tool| later_tool(input, tool));
    let tools = tools.collect::<Result<Vec<_>, _>>()?;
    Ok(json!({ "toolRefs": tools, "regionPins": pins }))
}

/// A sketch curve is a sketch and an entity; a plane or an edge is one reference.
fn cutting_tool(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let tool = input.single_pick("tool")?;
    if tool.starts_with("sketch:") {
        let (sketch, number) = input.curve_number("tool", &tool)?;
        return Ok(json!({ "toolSketchIndex": sketch.index, "toolLineIndex": number }));
    }
    Ok(json!({ "toolRef": later_tool(input, &tool)? }))
}

fn later_tool(input: &PanelInput<'_>, tool: &str) -> Result<String, DomainError> {
    if tool.starts_with("sketch:") {
        return input.curve_number("tool", tool).map(|_| tool.to_owned());
    }
    match tool.contains("plane/") {
        true => Ok(tool.to_owned()),
        false => input.entity_key("tool", tool, "edge"),
    }
}

/// The selected places as parameters of the surface `target`.
fn region_pins(input: &mut PanelInput<'_>, target: &str) -> Result<Vec<Value>, DomainError> {
    let mut places = Vec::new();
    for (id, (_, action)) in POINTS.into_iter().zip(ACTIONS) {
        let points = input.points(id)?;
        places.extend(points.into_iter().map(|point| (point, action)));
    }
    if places.is_empty() {
        return Ok(Vec::new());
    }
    let surface = SurfacingEntityRef {
        reference_key: target.to_owned(),
        ..Default::default()
    };
    let surface = resolve_surface_in((input.doc, input.part), &surface, "trim.regionPins")?;
    let pin = |(point, action): ([f64; 3], &str)| {
        let (uv, ..) = surface.patch.closest_point_uv(point);
        json!({ "uv": uv, "action": action })
    };
    Ok(places.into_iter().map(pin).collect())
}

pub(super) fn hydrate_trim(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    match def {
        PartFeatureDefinition::Surfacing(made) => shown_trim(made, (def, doc)).unwrap_or_default(),
        _ => InitialPanelValues::new(),
    }
}

fn shown_trim(
    made: &SurfacingFeatureDefinition,
    (def, doc): (&PartFeatureDefinition, &PartDocument),
) -> Option<InitialPanelValues> {
    let (stored, keep, regions) = trim_parts(operation(def)?)?;
    let limit = expr_val(regions.limit_projection, "cm");
    let mut shown = panel_map([
        ("surfaces", shown_surfaces(def)),
        ("limitProjection", limit),
    ]);
    let surface = current_surface(made, doc).unwrap_or_else(|| stored.clone());
    let steps = shown_stages(made, (regions, keep), &surface);
    STAGES.show("stages", &mut shown, &Steps { active: 0, steps });
    Some(shown)
}

fn trim_parts(
    operation: &SurfacingOperation,
) -> Option<(&NurbsSurfacePatch, TrimKeepRegion, &TrimRegions)> {
    match operation {
        SurfacingOperation::TrimSurface {
            base_surface,
            keep,
            regions,
            ..
        } => Some((base_surface, *keep, regions)),
        _ => None,
    }
}

const fn keep_name(keep: TrimKeepRegion) -> &'static str {
    match keep {
        TrimKeepRegion::KeepInside => "keepInside",
        TrimKeepRegion::KeepOutside => "keepOutside",
        TrimKeepRegion::Divide => "divide",
    }
}

/// The pins are parameters, and the panel shows their places on the surface as it is now.
fn current_surface(
    made: &SurfacingFeatureDefinition,
    doc: &PartDocument,
) -> Option<NurbsSurfacePatch> {
    let source = made.input_refs().body_refs.first()?;
    let found = surface_and_trim(&doc.to_eval_snapshot(), source, None);
    found.ok().map(|(surface, _)| surface)
}

/// The first trim and the later stages; nothing for a trim that lost a reference.
fn shown_stages(
    made: &SurfacingFeatureDefinition,
    (regions, keep): (&TrimRegions, TrimKeepRegion),
    surface: &NurbsSurfacePatch,
) -> Vec<InitialPanelValues> {
    let refs = made.input_refs();
    let Ok(tools) = ToolReferences::new(regions, (&refs.face_refs, &refs.sketch_curve_refs)) else {
        return Vec::new();
    };
    let first = (tools.first.into_iter().collect(), &regions.pins);
    let later = tools.stages.into_iter();
    let later = later.zip(regions.stages.iter().map(|stage| &stage.pins));
    let stages = std::iter::once(first).chain(later);
    let mut stages: Vec<_> = stages
        .map(|(tools, pins)| shown_stage(&tools, pins, surface))
        .collect();
    stages[0].insert("trimMode".into(), shown_choice(KEEP, keep_name(keep)));
    stages
}

fn shown_stage(
    tools: &[&SurfacingGeometryRef],
    pins: &[RegionPin],
    surface: &NurbsSurfacePatch,
) -> InitialPanelValues {
    let tools = tools.iter().filter_map(|tool| shown_reference(tool));
    let mut tools: Vec<_> = tools.collect();
    let more = tools.split_off(tools.len().min(1));
    let mut shown = panel_map([("tool", sel_val(tools)), (MORE_TOOLS, sel_val(more))]);
    for (id, (action, _)) in POINTS.into_iter().zip(ACTIONS) {
        let pins = pins.iter().filter(|pin| pin.action == action);
        let places = pins.map(|pin| point_text(surface.eval(pin.uv[0], pin.uv[1])));
        shown.insert(id.into(), sel_val(places.collect()));
    }
    shown
}

#[cfg(test)]
#[path = "trim_panel_tests.rs"]
mod tests;
