// SPDX-License-Identifier: GPL-2.0-only
//! Real `PropertyPanelSpec` control definitions for all 31 declarative 2D Sketch panels (#4306).

use super::SketchPanelKind;
use oblikovati_command_core::{
    PanelControlSpec, PanelLifecycleActions, PanelSection, PropertyPanelSpec, SelectorKind,
    ToolLaunchMode,
};
use oblikovati_foundation::Dimension;

/// Build a non-empty, domain-accurate [`PropertyPanelSpec`] for any [`SketchPanelKind`].
pub(super) fn build_panel_spec(kind: SketchPanelKind, mode: ToolLaunchMode) -> PropertyPanelSpec {
    let title = match mode {
        ToolLaunchMode::Create => kind.title().to_owned(),
        ToolLaunchMode::Edit { .. } => format!("Edit {}", kind.title()),
    };
    let mut spec = PropertyPanelSpec::new(kind.command_id(), title);
    spec.actions = PanelLifecycleActions::default();
    spec.sections = vec![PanelSection {
        id: "parameters".into(),
        title: "Parameters".into(),
        collapsed: false,
        controls: controls_for_kind(kind),
    }];
    spec
}

fn controls_for_kind(kind: SketchPanelKind) -> Vec<PanelControlSpec> {
    if let Some(c) = curve_primitive_controls(kind) {
        return c;
    }
    if let Some(c) = shape_primitive_controls(kind) {
        return c;
    }
    if let Some(c) = corner_and_edit_controls(kind) {
        return c;
    }
    if let Some(c) = transform_modify_controls(kind) {
        return c;
    }
    advanced_controls(kind)
}

fn curve_primitive_controls(kind: SketchPanelKind) -> Option<Vec<PanelControlSpec>> {
    Some(match kind {
        SketchPanelKind::Line => vec![
            qty("length", "Length", Dimension::Length, "20 mm"),
            qty("angle", "Angle", Dimension::Angle, "0 deg"),
            toggle("construction", "Construction", false),
        ],
        SketchPanelKind::Circle => vec![
            qty("diameter", "Diameter", Dimension::Length, "20 mm"),
            toggle("construction", "Construction", false),
        ],
        SketchPanelKind::Arc => vec![
            qty("radius", "Radius", Dimension::Length, "10 mm"),
            qty("sweep", "Sweep Angle", Dimension::Angle, "90 deg"),
        ],
        SketchPanelKind::Spline => spline_controls(),
        _ => return None,
    })
}

fn spline_controls() -> Vec<PanelControlSpec> {
    vec![
        choice(
            "fit_method",
            "Fit Method",
            &["Smooth", "Standard", "AutoCAD"],
            "Smooth",
        ),
        toggle("closed", "Closed Loop", false),
    ]
}

fn shape_primitive_controls(kind: SketchPanelKind) -> Option<Vec<PanelControlSpec>> {
    Some(match kind {
        SketchPanelKind::Rectangle => vec![
            qty("width", "Width", Dimension::Length, "20 mm"),
            qty("height", "Height", Dimension::Length, "10 mm"),
        ],
        SketchPanelKind::Ellipse => vec![
            qty("major_radius", "Major Radius", Dimension::Length, "20 mm"),
            qty("minor_radius", "Minor Radius", Dimension::Length, "10 mm"),
        ],
        SketchPanelKind::Polygon => polygon_controls(),
        SketchPanelKind::Slot => vec![
            qty("length", "Slot Length", Dimension::Length, "30 mm"),
            qty("width", "Slot Width", Dimension::Length, "10 mm"),
        ],
        SketchPanelKind::Point => point_controls(),
        _ => return None,
    })
}

fn polygon_controls() -> Vec<PanelControlSpec> {
    vec![
        text("sides", "Sides", "6", true),
        choice(
            "mode",
            "Method",
            &["Inscribed", "Circumscribed"],
            "Inscribed",
        ),
    ]
}

fn point_controls() -> Vec<PanelControlSpec> {
    vec![
        qty("x", "X", Dimension::Length, "0 mm"),
        qty("y", "Y", Dimension::Length, "0 mm"),
        toggle("center_point", "Center Point", false),
    ]
}

fn corner_and_edit_controls(kind: SketchPanelKind) -> Option<Vec<PanelControlSpec>> {
    Some(match kind {
        SketchPanelKind::Fillet => vec![
            selector("curves", "Curves", SelectorKind::SketchEntity, 2, Some(2)),
            qty("distance", "Radius", Dimension::Length, "2 mm"),
        ],
        SketchPanelKind::Chamfer => chamfer_controls(),
        SketchPanelKind::Trim | SketchPanelKind::Extend | SketchPanelKind::Split => {
            vec![selector(
                "curves",
                "Target Curves",
                SelectorKind::SketchEntity,
                1,
                None,
            )]
        }
        SketchPanelKind::Offset => offset_controls(),
        _ => return None,
    })
}

fn chamfer_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("curves", "Curves", SelectorKind::SketchEntity, 2, Some(2)),
        qty("distance", "Distance 1", Dimension::Length, "2 mm"),
        qty("distance2", "Distance 2", Dimension::Length, "2 mm"),
    ]
}

fn offset_controls() -> Vec<PanelControlSpec> {
    vec![
        selector(
            "curves",
            "Loop / Curve",
            SelectorKind::SketchEntity,
            1,
            None,
        ),
        qty("distance", "Offset Distance", Dimension::Length, "5 mm"),
        toggle("loop_select", "Loop Select", true),
    ]
}

fn transform_modify_controls(kind: SketchPanelKind) -> Option<Vec<PanelControlSpec>> {
    Some(match kind {
        SketchPanelKind::Mirror => vec![
            selector("entities", "Select", SelectorKind::SketchEntity, 1, None),
            selector("mirror_line", "Mirror Line", SelectorKind::Axis, 1, Some(1)),
        ],
        SketchPanelKind::Move | SketchPanelKind::Copy | SketchPanelKind::Stretch => {
            delta_transform_controls()
        }
        SketchPanelKind::Rotate => vec![
            selector("entities", "Select", SelectorKind::SketchEntity, 1, None),
            qty("angle", "Angle", Dimension::Angle, "45 deg"),
        ],
        SketchPanelKind::Scale => vec![
            selector("entities", "Select", SelectorKind::SketchEntity, 1, None),
            qty("scale_factor", "Scale Factor", Dimension::Unitless, "2"),
        ],
        _ => return None,
    })
}

fn delta_transform_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("entities", "Select", SelectorKind::SketchEntity, 1, None),
        qty("dx", "Delta X", Dimension::Length, "10 mm"),
        qty("dy", "Delta Y", Dimension::Length, "0 mm"),
    ]
}

fn advanced_controls(kind: SketchPanelKind) -> Vec<PanelControlSpec> {
    if let Some(c) = pattern_and_block_controls(kind) {
        return c;
    }
    annotation_and_glyph_controls(kind)
}

fn pattern_and_block_controls(kind: SketchPanelKind) -> Option<Vec<PanelControlSpec>> {
    Some(match kind {
        SketchPanelKind::RectangularPattern => rect_pattern_controls(),
        SketchPanelKind::CircularPattern => circ_pattern_controls(),
        SketchPanelKind::CreateBlock => vec![
            selector("entities", "Geometry", SelectorKind::SketchEntity, 1, None),
            text("name", "Block Name", "Block1", true),
        ],
        SketchPanelKind::PlaceBlock => place_block_controls(),
        _ => return None,
    })
}

fn rect_pattern_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("entities", "Geometry", SelectorKind::SketchEntity, 1, None),
        text("count1", "Count 1", "2", true),
        qty("spacing1", "Spacing 1", Dimension::Length, "10 mm"),
    ]
}

fn circ_pattern_controls() -> Vec<PanelControlSpec> {
    vec![
        selector("entities", "Geometry", SelectorKind::SketchEntity, 1, None),
        text("count", "Count", "6", true),
        qty("angle", "Angle", Dimension::Angle, "360 deg"),
    ]
}

fn place_block_controls() -> Vec<PanelControlSpec> {
    vec![
        text("definition", "Definition", "Block1", true),
        qty("scale", "Scale", Dimension::Unitless, "1"),
        qty("rotation", "Rotation", Dimension::Angle, "0 deg"),
    ]
}

fn annotation_and_glyph_controls(kind: SketchPanelKind) -> Vec<PanelControlSpec> {
    match kind {
        SketchPanelKind::Text => text_panel_controls(),
        SketchPanelKind::EquationCurve => equation_curve_controls(),
        SketchPanelKind::ProjectGeometry => vec![
            selector("refs", "Geometry", SelectorKind::AnyEntity, 1, None),
            toggle("associative", "Associative", true),
        ],
        SketchPanelKind::DimensionProperties => vec![
            text("expression", "Expression", "10 mm", true),
            toggle("driven", "Driven Dimension", false),
        ],
        SketchPanelKind::ConstraintGlyphs => {
            vec![toggle("show_constraints", "Show All Constraints", true)]
        }
        _ => vec![toggle("show_dof", "Show Degrees of Freedom", true)],
    }
}

fn text_panel_controls() -> Vec<PanelControlSpec> {
    vec![
        text("content", "Text", "Label", true),
        qty("height", "Height", Dimension::Length, "5 mm"),
    ]
}

fn equation_curve_controls() -> Vec<PanelControlSpec> {
    vec![
        text("x_expr", "x(t)", "t", true),
        text("y_expr", "y(t)", "t * t", true),
        text("domain", "t Range", "0..1", true),
    ]
}

fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count,
        selected_count: 0,
    }
}

fn qty(id: &str, label: &str, dimension: Dimension, expression: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expression.into(),
        parameter_menu: true,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text(id: &str, label: &str, value: &str, required: bool) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required,
    }
}

fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).into()).collect(),
        selected: selected.into(),
        radio: false,
    }
}
