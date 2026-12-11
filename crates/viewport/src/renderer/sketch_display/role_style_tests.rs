// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::sketch::SketchEntityConstraintState;

#[test]
fn axis_style_has_priority_over_its_effective_construction_role() {
    assert_eq!(curve_role_line_style(false, false), AspectTypeOfLine::Solid);
    assert_eq!(curve_role_line_style(true, false), AspectTypeOfLine::Dash);
    assert_eq!(
        curve_role_line_style(false, true),
        AspectTypeOfLine::Dotdash
    );
    assert_eq!(curve_role_line_style(true, true), AspectTypeOfLine::Dotdash);
}

#[test]
fn entity_color_overrides_sketch_color_but_selection_wins() {
    use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchEntityFormat};
    use oblikovati_model::{
        document_sketch::DocumentSketchId,
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    };
    let id = SketchEntityId(7);
    let mut geometry = Sketch2D::default();
    geometry.add_point(id, [0.0, 0.0]).unwrap();
    let format = SketchEntityFormat {
        override_color: Color {
            r: 255,
            g: 0,
            b: 0,
            opacity: 1.0,
            source: OVERRIDE_COLOR_SOURCE,
        },
        ..Default::default()
    };
    geometry.set_entity_format(id, format).unwrap();
    let blue = Rgba {
        r: 0.0,
        g: 0.0,
        b: 1.0,
        a: 1.0,
    };
    let red = Rgba {
        r: 1.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let green = Rgba {
        r: 0.0,
        g: 1.0,
        b: 0.0,
        a: 1.0,
    };
    let sketch = ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry,
        blocks: Vec::new(),
        curvature: Vec::new(),
        line_color: Some(blue.clone()),
        entity_states: Default::default(),
        wrapped_cylinder: None,
    };
    let palette = crate::ViewportSketchPalette {
        geometry: green.clone(),
        selected: blue.clone(),
        ..Default::default()
    };
    assert_eq!(entity_color(&sketch, id, false, false, None, &palette), red);
    assert_eq!(entity_color(&sketch, id, true, false, None, &palette), blue);
    let override_color = Color {
        r: 0,
        g: 255,
        b: 0,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    };
    assert_eq!(
        entity_color(&sketch, id, false, false, Some(&override_color), &palette),
        green
    );
    assert_eq!(
        entity_color(&sketch, id, true, false, Some(&override_color), &palette),
        blue
    );
    assert_eq!(
        entity_color(&sketch, SketchEntityId(8), false, false, None, &palette),
        blue
    );
}

#[test]
fn entity_color_uses_distinct_constraint_and_role_state_colors() {
    use oblikovati_model::{
        document_sketch::DocumentSketchId,
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
        theme::ThemeDefinition,
    };
    let theme = ThemeDefinition::dark().unwrap();
    let palette = crate::ViewportSketchPalette::from_tokens(|t| theme.color(t));
    let mut entity_states = std::collections::BTreeMap::new();
    entity_states.insert(
        SketchEntityId(1),
        SketchEntityConstraintState::UnderConstrained,
    );
    entity_states.insert(
        SketchEntityId(2),
        SketchEntityConstraintState::FullyConstrained,
    );
    entity_states.insert(
        SketchEntityId(3),
        SketchEntityConstraintState::OverConstrained,
    );
    entity_states.insert(SketchEntityId(4), SketchEntityConstraintState::Construction);
    entity_states.insert(SketchEntityId(5), SketchEntityConstraintState::Projected);
    let sketch = ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry: Sketch2D::default(),
        blocks: Vec::new(),
        curvature: Vec::new(),
        line_color: None,
        entity_states,
        wrapped_cylinder: None,
    };
    let colors: Vec<_> = (1..=5)
        .map(|id| entity_color(&sketch, SketchEntityId(id), false, false, None, &palette))
        .collect();
    assert_eq!(colors[0], *palette.geometry());
    assert_eq!(colors[1], *palette.fully_constrained());
    assert_eq!(colors[2], *palette.over_constrained());
    assert_eq!(colors[3], *palette.construction());
    assert_eq!(colors[4], *palette.projected());
    for (i, left) in colors.iter().enumerate() {
        for (j, right) in colors.iter().enumerate() {
            if i != j {
                assert_ne!(left, right, "states {i} and {j} must use distinct colors");
            }
        }
    }
}

#[test]
fn show_format_controls_entity_line_style_width_and_color() {
    use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchEntityFormat, SketchLineType};
    use oblikovati_model::{
        document_sketch::DocumentSketchId,
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    };
    let id = SketchEntityId(3);
    let mut geometry = Sketch2D::default();
    geometry.add_point(id, [0.0, 0.0]).unwrap();
    geometry
        .set_entity_format(
            id,
            SketchEntityFormat {
                line_type: SketchLineType("BORDER".into()),
                override_color: Color {
                    r: 255,
                    g: 0,
                    b: 0,
                    opacity: 1.0,
                    source: OVERRIDE_COLOR_SOURCE,
                },
                line_weight: 3.99,
            },
        )
        .unwrap();
    let sketch = ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry,
        blocks: Vec::new(),
        curvature: Vec::new(),
        line_color: None,
        entity_states: Default::default(),
        wrapped_cylinder: None,
    };
    let entity = SketchDisplayEntity {
        entity: id,
        construction: false,
        centerline: false,
        primitive: SketchDisplayPrimitive::Point([0.0, 0.0]),
    };
    let palette = crate::ViewportSketchPalette::default();
    assert_eq!(
        entity_line_style(&sketch, &entity, true),
        AspectTypeOfLine::Dotdash
    );
    assert_eq!(
        entity_line_style(&sketch, &entity, false),
        AspectTypeOfLine::Solid
    );
    assert!(entity_line_width(&sketch, &entity, true) > 5.0);
    assert_eq!(entity_line_width(&sketch, &entity, false), 1.0);
    assert_eq!(
        entity_style::entity_color_for(&sketch, id, false, false, None, &palette, false),
        palette.geometry
    );
}

#[test]
fn entity_line_type_override_supersedes_default_role_style() {
    use oblikovati_api::types::{SKETCH_LINE_DASHED, SketchEntityFormat};
    use oblikovati_model::{
        document_sketch::DocumentSketchId,
        sketch::{Sketch2D, SketchEntityId, SketchPlane},
    };
    let id = SketchEntityId(3);
    let mut geometry = Sketch2D::default();
    geometry.add_point(SketchEntityId(1), [0.0, 0.0]).unwrap();
    geometry.add_point(SketchEntityId(2), [4.0, 0.0]).unwrap();
    geometry
        .add_line(id, [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    geometry
        .set_entity_format(
            id,
            SketchEntityFormat {
                line_type: SKETCH_LINE_DASHED,
                ..Default::default()
            },
        )
        .unwrap();
    let sketch = ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry,
        blocks: Vec::new(),
        curvature: Vec::new(),
        line_color: None,
        entity_states: Default::default(),
        wrapped_cylinder: None,
    };
    let entity = SketchDisplayEntity {
        entity: id,
        construction: false,
        centerline: false,
        primitive: SketchDisplayPrimitive::Curve(vec![[0.0, 0.0], [4.0, 0.0]]),
    };
    assert_eq!(
        entity_line_style(&sketch, &entity, true),
        AspectTypeOfLine::Dash
    );
}
