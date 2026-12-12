// SPDX-License-Identifier: GPL-2.0-only
//! Live headless `PropertyPanelSpec` builders for all 45 2D sketch tools,
//! including `CustomViewId("SketchRichText")` for `Sketch.Text`.

use super::{SketchToolKind, tool_meta::meta_for};
use oblikovati_command_core::{
    CustomViewId, PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::Dimension;

/// Canonical [`CustomViewId`] key rendered by `Sketch.Text` for rich formatted text editing.
pub(crate) const SKETCH_RICH_TEXT_VIEW: &str = "SketchRichText";

/// Live mutable panel parameters owned by an active sketch tool session.
#[derive(Clone, Debug)]
pub(crate) struct ToolPanelState {
    pub primary_expr: String,
    pub secondary_expr: String,
    pub text_value: String,
    pub sides: u32,
    pub construction: bool,
    pub selected_count: usize,
}

impl ToolPanelState {
    pub(crate) fn for_kind(kind: SketchToolKind) -> Self {
        Self {
            primary_expr: default_primary_expr(kind).into(),
            secondary_expr: "5 mm".into(),
            text_value: default_text_value(kind).into(),
            sides: 6,
            construction: false,
            selected_count: 0,
        }
    }
}

pub(crate) fn build_tool_panel(kind: SketchToolKind, state: &ToolPanelState) -> PropertyPanelSpec {
    let meta = meta_for(kind);
    let mut spec = PropertyPanelSpec::new(meta.command_id, meta.label);
    spec.sections.push(PanelSection {
        id: "sketch_inputs".into(),
        title: meta.label.into(),
        collapsed: false,
        controls: controls_for(kind, state),
    });
    spec.validate();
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

fn controls_for(kind: SketchToolKind, state: &ToolPanelState) -> Vec<PanelControlSpec> {
    match kind {
        SketchToolKind::Text => text_controls(state),
        SketchToolKind::Polygon => polygon_controls(state),
        SketchToolKind::EquationCurve => equation_curve_controls(state),
        SketchToolKind::CreateBlock | SketchToolKind::PlaceBlock => block_controls(state),
        k if is_selector_only(k) => selector_controls(state, selector_min(k)),
        _ => numeric_controls(kind, state),
    }
}

fn is_selector_only(kind: SketchToolKind) -> bool {
    matches!(
        kind,
        SketchToolKind::TangentCircle
            | SketchToolKind::Trim
            | SketchToolKind::Extend
            | SketchToolKind::Split
            | SketchToolKind::Mirror
            | SketchToolKind::BridgeCurve
            | SketchToolKind::ProjectGeometry
            | SketchToolKind::AutoDimension
            | SketchToolKind::Centerline
            | SketchToolKind::Construction
            | SketchToolKind::ExplodeBlock
    )
}

fn selector_min(kind: SketchToolKind) -> usize {
    match kind {
        SketchToolKind::AutoDimension => 0,
        SketchToolKind::BridgeCurve | SketchToolKind::Mirror => 2,
        SketchToolKind::TangentCircle => 3,
        _ => 1,
    }
}

fn text_controls(state: &ToolPanelState) -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::CustomView {
            id: "rich_text_editor".into(),
            label: "Rich Text".into(),
            view_id: CustomViewId(SKETCH_RICH_TEXT_VIEW.into()),
        },
        PanelControlSpec::TextInput {
            id: "text".into(),
            label: "Text".into(),
            value: state.text_value.clone(),
            required: true,
        },
        quantity_control("primary", "Height", &state.primary_expr),
    ]
}

fn polygon_controls(state: &ToolPanelState) -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::TextInput {
            id: "sides".into(),
            label: "Sides".into(),
            value: state.sides.to_string(),
            required: true,
        },
        quantity_control("primary", "Radius", &state.primary_expr),
        construction_toggle(state.construction),
    ]
}

fn equation_curve_controls(state: &ToolPanelState) -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::TextInput {
            id: "text".into(),
            label: "x(t); y(t)".into(),
            value: state.text_value.clone(),
            required: true,
        },
        quantity_control("primary", "t min", &state.primary_expr),
        quantity_control("secondary", "t max", &state.secondary_expr),
        construction_toggle(state.construction),
    ]
}

fn block_controls(state: &ToolPanelState) -> Vec<PanelControlSpec> {
    vec![
        PanelControlSpec::TextInput {
            id: "text".into(),
            label: "Block Name".into(),
            value: state.text_value.clone(),
            required: true,
        },
        PanelControlSpec::Selector {
            id: "entities".into(),
            label: "Geometry".into(),
            kind: SelectorKind::SketchEntity,
            min_count: 0,
            max_count: None,
            selected_count: state.selected_count,
        },
    ]
}

fn selector_controls(state: &ToolPanelState, min_count: usize) -> Vec<PanelControlSpec> {
    vec![PanelControlSpec::Selector {
        id: "entities".into(),
        label: "Selection".into(),
        kind: SelectorKind::SketchEntity,
        min_count,
        max_count: None,
        selected_count: state.selected_count,
    }]
}

fn numeric_controls(kind: SketchToolKind, state: &ToolPanelState) -> Vec<PanelControlSpec> {
    let mut controls = vec![quantity_control(
        "primary",
        primary_label(kind),
        &state.primary_expr,
    )];
    if needs_secondary(kind) {
        controls.push(quantity_control(
            "secondary",
            "Width / Minor",
            &state.secondary_expr,
        ));
    }
    controls.push(construction_toggle(state.construction));
    controls
}

fn quantity_control(id: &str, label: &str, expr: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension: Dimension::Length,
        expression: expr.into(),
        parameter_menu: true,
    }
}

fn construction_toggle(checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: "construction".into(),
        label: "Construction".into(),
        checked,
    }
}

fn primary_label(kind: SketchToolKind) -> &'static str {
    match kind {
        SketchToolKind::Circle | SketchToolKind::ThreePointCircle | SketchToolKind::Fillet => {
            "Radius"
        }
        SketchToolKind::Offset
        | SketchToolKind::Chamfer
        | SketchToolKind::RectangularPattern
        | SketchToolKind::CircularPattern => "Distance",
        SketchToolKind::Rotate => "Angle",
        SketchToolKind::Scale => "Factor",
        _ => "Length",
    }
}

fn needs_secondary(kind: SketchToolKind) -> bool {
    matches!(
        kind,
        SketchToolKind::Rectangle
            | SketchToolKind::CenterRectangle
            | SketchToolKind::ThreePointRectangle
            | SketchToolKind::ThreePointCenterRectangle
            | SketchToolKind::Ellipse
            | SketchToolKind::StraightSlot
            | SketchToolKind::SlotOverall
            | SketchToolKind::SlotCenterPoint
            | SketchToolKind::ArcSlot
            | SketchToolKind::SlotCenterPointArc
            | SketchToolKind::RectangularPattern
    )
}

fn default_primary_expr(kind: SketchToolKind) -> &'static str {
    match kind {
        SketchToolKind::Fillet | SketchToolKind::Chamfer | SketchToolKind::Offset => "2 mm",
        SketchToolKind::Text => "3.5 mm",
        _ => "10 mm",
    }
}

fn default_text_value(kind: SketchToolKind) -> &'static str {
    match kind {
        SketchToolKind::Text => "Label",
        SketchToolKind::EquationCurve => "10 mm * t; 5 mm * sin(t)",
        SketchToolKind::CreateBlock | SketchToolKind::PlaceBlock => "Block1",
        _ => "",
    }
}
