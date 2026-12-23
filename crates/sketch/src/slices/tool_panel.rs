// SPDX-License-Identifier: GPL-2.0-only
//! Property panels of the 2D sketch tools, built from the field table of each tool.

use super::{
    SketchToolKind,
    tool_fields::{ToolField, fields_for, picks_for},
    tool_meta::meta_for,
    tool_recipe::SketchToolRecipe,
};
use oblikovati_command_core::{
    CustomViewId, PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::Dimension;

/// Canonical [`CustomViewId`] key rendered by `Sketch.Text` for rich formatted text editing.
pub(crate) const SKETCH_RICH_TEXT_VIEW: &str = "SketchRichText";

pub(crate) fn build_tool_panel(recipe: &SketchToolRecipe) -> PropertyPanelSpec {
    let meta = meta_for(recipe.kind);
    let mut spec = PropertyPanelSpec::new(meta.command_id, meta.label);
    spec.sections.push(PanelSection {
        id: "sketch_inputs".into(),
        title: meta.label.into(),
        collapsed: false,
        controls: controls_for(recipe),
    });
    spec
}

pub(crate) fn panel_has_control(spec: &PropertyPanelSpec, field_id: &str) -> bool {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .any(|c| control_id(c) == field_id)
}

fn control_id(ctrl: &PanelControlSpec) -> &str {
    match ctrl {
        PanelControlSpec::Selector { id, .. }
        | PanelControlSpec::QuantityInput { id, .. }
        | PanelControlSpec::EnumChoice { id, .. }
        | PanelControlSpec::Toggle { id, .. }
        | PanelControlSpec::TextInput { id, .. }
        | PanelControlSpec::CustomView { id, .. } => id,
    }
}

fn controls_for(recipe: &SketchToolRecipe) -> Vec<PanelControlSpec> {
    let kind = recipe.kind;
    let mut controls = Vec::new();
    if kind == SketchToolKind::Text {
        controls.push(PanelControlSpec::CustomView {
            id: "rich_text_editor".into(),
            label: "Rich Text".into(),
            view_id: CustomViewId(SKETCH_RICH_TEXT_VIEW.into()),
        });
    }
    controls.extend(selector(recipe));
    controls.extend(fields_for(kind).iter().map(|field| {
        let value = recipe.fields.get(field.id).cloned().unwrap_or_default();
        field_control(field, value)
    }));
    if kind == SketchToolKind::Polygon {
        controls.push(toggle(
            "circumscribed",
            "Circumscribed",
            recipe.circumscribed,
        ));
    }
    if matches!(kind, SketchToolKind::Rotate | SketchToolKind::Scale) {
        controls.push(toggle("copy", "Copy", recipe.copy));
    }
    if kind == SketchToolKind::Line {
        controls.push(toggle("arc", "Next segment is a tangent arc", recipe.arc));
    }
    if draws_curves(kind) {
        controls.push(toggle("construction", "Construction", recipe.construction));
    }
    controls
}

fn selector(recipe: &SketchToolRecipe) -> Option<PanelControlSpec> {
    let min_count = picks_for(recipe.kind).entities;
    let optional = recipe.kind == SketchToolKind::Centerline;
    (min_count > 0 || optional).then(|| PanelControlSpec::Selector {
        id: "entities".into(),
        label: "Selection".into(),
        kind: SelectorKind::SketchEntity,
        min_count,
        max_count: None,
        selected_count: recipe.entities.len(),
    })
}

/// An optional quantity is a text input, because an empty quantity input is an error.
fn field_control(field: &ToolField, value: String) -> PanelControlSpec {
    let (id, label) = (field.id.into(), field.label.into());
    if !field.options.is_empty() {
        return PanelControlSpec::EnumChoice {
            id,
            label,
            options: field
                .options
                .iter()
                .map(|option| (*option).into())
                .collect(),
            selected: value,
            radio: false,
        };
    }
    let is_quantity = matches!(field.dimension, Dimension::Length | Dimension::Angle);
    if is_quantity && field.is_required() {
        return PanelControlSpec::QuantityInput {
            id,
            label,
            dimension: field.dimension,
            expression: value,
            parameter_menu: true,
        };
    }
    PanelControlSpec::TextInput {
        id,
        label,
        value,
        required: field.is_required(),
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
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
