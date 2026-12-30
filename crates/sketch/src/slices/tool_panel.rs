// SPDX-License-Identifier: GPL-2.0-only
//! Property panels of the 2D sketch tools, built from the field table of each tool.

use super::{
    SketchToolKind,
    auto_dimension_tool::{auto_dimension_controls, finish_auto_dimension_panel},
    block_stage::{finish_block_panel, pick_switches},
    chamfer_shape::{dimensions_switch, hides_value, method_choice},
    equation_shape::equation_controls,
    fillet_memory::{OWN_RADIUS, has_own_radius},
    offset_stage::offset_switches,
    pattern_panel::{finish_pattern_panel, pattern_controls},
    pattern_stage::is_pattern,
    polygon_shape::{SIDES, hides_field, mode_choice},
    tool_fields::{ToolField, picks_for},
    tool_meta::meta_for,
    tool_recipe::SketchToolRecipe,
    tool_steps::step_fields,
    transform_stage::{finish_staged_panel, is_staged, staged_controls},
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};
use oblikovati_foundation::Dimension;

pub(crate) fn build_tool_panel(recipe: &SketchToolRecipe) -> PropertyPanelSpec {
    let meta = meta_for(recipe.kind);
    let mut spec = PropertyPanelSpec::new(meta.command_id, meta.label);
    spec.sections.push(PanelSection {
        id: "sketch_inputs".into(),
        title: meta.label.into(),
        collapsed: false,
        controls: controls_for(recipe),
    });
    if recipe.kind == SketchToolKind::Mirror && !mirror_recipe_allows_self_symmetric(recipe) {
        spec.disabled_fields.insert("self_symmetric".into());
    }
    finish_staged_panel(recipe, &mut spec);
    finish_block_panel(recipe, &mut spec);
    finish_pattern_panel(recipe, &mut spec);
    finish_auto_dimension_panel(recipe, &mut spec);
    spec
}

fn mirror_recipe_allows_self_symmetric(recipe: &SketchToolRecipe) -> bool {
    let Some((mirror_line, sources)) = recipe.entities.split_last() else {
        return false;
    };
    let mirror_id = mirror_line.split('@').next().unwrap_or(mirror_line);
    !sources.is_empty()
        && sources
            .iter()
            .all(|src| src.split('@').next().unwrap_or(src) != mirror_id)
}

pub(crate) fn mirror_allows_self_symmetric(
    sketch: &crate::Sketch2D,
    entities: &[crate::SketchEntityId],
) -> bool {
    let Some((mirror_line, sources)) = entities.split_last() else {
        return false;
    };
    if sources.is_empty() || sketch.line(*mirror_line).is_err() || sources.contains(mirror_line) {
        return false;
    }
    sources.iter().any(|id| {
        sketch
            .splines()
            .iter()
            .any(|s| s.id() == *id || s.points().contains(id))
    })
}

pub(crate) fn panel_has_control(spec: &PropertyPanelSpec, field_id: &str) -> bool {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .any(|c| c.id() == field_id)
}

fn controls_for(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    match recipe.kind {
        SketchToolKind::AutoDimension => auto_dimension_controls(recipe),
        kind if is_pattern(kind) => pattern_controls(recipe),
        _ => field_controls(recipe),
    }
}

fn field_controls(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let mut controls = Vec::new();
    controls.extend(selector(recipe));
    if recipe.kind == SketchToolKind::CreateBlock {
        controls.extend(pick_switches(recipe));
    }
    controls.extend(method_choice(recipe));
    match equation_controls(recipe) {
        Some(inputs) => controls.extend(inputs),
        None => controls.extend(value_controls(recipe)),
    }
    append_tool_toggles(recipe, &mut controls);
    if recipe.kind == SketchToolKind::Text {
        controls.push(update_button(recipe));
    }
    controls
}

fn value_controls(recipe: &SketchToolRecipe) -> impl Iterator<Item = PanelControlSpec> {
    let hides = |id| hides_field(recipe, id) || hides_value(recipe, id);
    let shown = step_fields(recipe).filter(move |field| !hides(field.id));
    shown.map(|field| {
        let value = recipe.fields.get(field.id).cloned().unwrap_or_default();
        match recipe.kind {
            // The method shows only the values that it needs, thus none of them is optional.
            SketchToolKind::Chamfer => quantity_control(field, value),
            _ => field_control(field, value),
        }
    })
}

/// Update shows the text in the sketch, thus it needs a text.
fn update_button(recipe: &SketchToolRecipe) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: "update".into(),
        label: "Update".into(),
        enabled: !recipe.text("text").trim().is_empty(),
    }
}

fn append_tool_toggles(recipe: &SketchToolRecipe, controls: &mut Vec<PanelControlSpec>) {
    if is_staged(recipe.kind) {
        controls.extend(staged_controls(recipe));
    }
    controls.extend(offset_switches(recipe));
    if let Some(specific) = kind_specific_toggle(recipe) {
        controls.push(specific);
    }
    if draws_curves(recipe.kind) {
        controls.push(toggle("construction", "Construction", recipe.construction));
    }
}

fn kind_specific_toggle(recipe: &SketchToolRecipe) -> Option<PanelControlSpec> {
    use SketchToolKind as K;
    Some(match recipe.kind {
        K::Polygon => mode_choice(recipe),
        K::Point => toggle("center_point", "Center Point", recipe.center_point),
        K::Move | K::Scale | K::Stretch => toggle("copy", "Copy", recipe.copy),
        K::Line => toggle("arc", "Next segment is a tangent arc", recipe.arc),
        K::Fillet => toggle(OWN_RADIUS, "Equal", has_own_radius(recipe)),
        K::Chamfer => dimensions_switch(recipe),
        K::Mirror => toggle("self_symmetric", "Self Symmetric", recipe.self_symmetric),
        _ => return None,
    })
}

fn selector(recipe: &SketchToolRecipe) -> Option<PanelControlSpec> {
    let picks = picks_for(recipe.kind).entities;
    let optional = recipe.kind == SketchToolKind::Centerline;
    let label = match recipe.kind {
        SketchToolKind::CreateBlock => "Geometry",
        _ => "Selection",
    };
    (picks > 0 || optional).then(|| PanelControlSpec::Selector {
        id: "entities".into(),
        label: label.into(),
        kind: SelectorKind::SketchEntity,
        // OK closes these tools also without a pick, because each corner is complete at its last pick.
        min_count: picks * usize::from(!blends_corner(recipe.kind)),
        max_count: None,
        selected_count: recipe.entities.len(),
    })
}

pub(super) fn blends_corner(kind: SketchToolKind) -> bool {
    matches!(kind, SketchToolKind::Fillet | SketchToolKind::Chamfer)
}

fn quantity_control(field: &ToolField, expression: String) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: field.id.into(),
        label: field.label.into(),
        dimension: field.dimension,
        expression,
        parameter_menu: true,
    }
}

fn option_control(field: &ToolField, selected: String) -> PanelControlSpec {
    let options = field.options.iter().map(|option| (*option).into());
    PanelControlSpec::EnumChoice {
        id: field.id.into(),
        label: field.label.into(),
        options: options.collect(),
        selected,
        radio: false,
    }
}

/// An optional quantity is a text input, because an empty quantity input is an error.
pub(super) fn field_control(field: &ToolField, value: String) -> PanelControlSpec {
    if !field.options.is_empty() {
        return option_control(field, value);
    }
    // A number of copies or sides can also be a parameter, thus its field has the menu for them.
    let is_quantity = matches!(field.dimension, Dimension::Length | Dimension::Angle)
        || matches!(field.id, SIDES | "rows");
    if is_quantity && field.is_required() {
        return quantity_control(field, value);
    }
    PanelControlSpec::TextInput {
        id: field.id.into(),
        label: field.label.into(),
        value,
        required: field.is_required(),
    }
}

pub(super) fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn draws_curves(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    let draws = picks_for(kind).entities == 0 && kind != K::Centerline;
    let no_curve = matches!(
        kind,
        K::Point
            | K::Text
            | K::AutoDimension
            | K::PlaceBlock
            | K::RegionProperties
            | K::Doctor
            | K::EditCoordinateSystem
    );
    let blend = matches!(
        kind,
        K::Fillet | K::Chamfer | K::BridgeCurve | K::TangentCircle
    );
    blend || (draws && !no_curve)
}
