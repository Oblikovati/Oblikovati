// SPDX-License-Identifier: GPL-2.0-only
use super::blocks::transform_point;
use super::curvature::comb_paths;
use super::display::sample_display_batch;
use super::entity_style::{
    entity_color_for, entity_line_style_with_override, entity_line_width_with_override,
};

use super::types::{
    SketchLineStyle, SketchOverlayPalette, ViewportSketchDisplay, ViewportSketchSelection,
};
use crate::document_sketch::{DocumentSketchId, SketchBlockInstance};
use crate::kernel::planar_curve::{
    PlanarCurvatureStation,
    sketch::{SketchDisplayEntity, SketchDisplayPrimitive},
};
use crate::sketch::{Sketch2D, SketchEntityConstraintState, SketchEntityId, SketchPlane};
use oblikovati_api::types::Rgba;

fn sample_palette() -> SketchOverlayPalette {
    SketchOverlayPalette {
        geometry: Rgba {
            r: 0.2,
            g: 0.6,
            b: 1.0,
            a: 1.0,
        },
        fully_constrained: Rgba {
            r: 0.9,
            g: 0.9,
            b: 0.95,
            a: 1.0,
        },
        over_constrained: Rgba {
            r: 0.95,
            g: 0.2,
            b: 0.2,
            a: 1.0,
        },
        construction: Rgba {
            r: 0.95,
            g: 0.55,
            b: 0.15,
            a: 1.0,
        },
        projected: Rgba {
            r: 0.95,
            g: 0.85,
            b: 0.15,
            a: 1.0,
        },
        preview: Rgba {
            r: 0.3,
            g: 0.9,
            b: 0.4,
            a: 1.0,
        },
        selected: Rgba {
            r: 0.1,
            g: 0.5,
            b: 0.95,
            a: 1.0,
        },
        candidate: Rgba {
            r: 1.0,
            g: 0.8,
            b: 0.1,
            a: 1.0,
        },
        curvature: Rgba {
            r: 0.2,
            g: 0.85,
            b: 0.35,
            a: 1.0,
        },
    }
}

#[test]
fn curvature_comb_preserves_outward_teeth_and_validates_envelope_ratio() {
    let stations = [
        PlanarCurvatureStation {
            position: [2., 0.],
            curvature: [-2., 0.],
        },
        PlanarCurvatureStation {
            position: [0., 1.],
            curvature: [0., -0.25],
        },
    ];
    assert_eq!(
        comb_paths(&stations, 0.25).unwrap(),
        [
            vec![[2., 0.], [2.5, 0.]],
            vec![[0., 1.], [0., 1.0625]],
            vec![[2.5, 0.], [0., 1.0625]],
        ]
    );
    assert_eq!(comb_paths(&stations, 0.5).unwrap()[0], [[2., 0.], [3., 0.]]);
    assert!(comb_paths(&stations, 0.).unwrap().is_empty());
    assert!(comb_paths(&stations, 1.5).is_err());
}

#[test]
fn block_placement_rotates_scales_translates_and_refuses_overflow() {
    let instance = SketchBlockInstance::new(
        SketchEntityId(1),
        "Rib",
        [3., 4.],
        std::f64::consts::FRAC_PI_2,
        2.,
    )
    .unwrap();
    let result = transform_point([1., 0.], &instance).unwrap();
    assert!((result[0] - 3.).abs() < 1e-12 && (result[1] - 6.).abs() < 1e-12);
    let huge = SketchBlockInstance::new(SketchEntityId(2), "Rib", [0., 0.], 0., f64::MAX).unwrap();
    assert!(
        transform_point([2., 0.], &huge)
            .unwrap_err()
            .contains("finite")
    );
}

#[test]
fn display_batch_and_entity_roles_resolve_colors_and_styles() {
    let mut geometry = Sketch2D::default();
    let p1 = SketchEntityId(1);
    let p2 = SketchEntityId(2);
    let line = SketchEntityId(3);
    geometry.add_point(p1, [0., 0.]).unwrap();
    geometry.add_point(p2, [4., 0.]).unwrap();
    geometry.add_line(line, [p1, p2]).unwrap();
    let mut sketch = ViewportSketchDisplay {
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry,
        text_declines: Vec::new(),
        blocks: Vec::new(),
        line_color: None,
        curvature: Vec::new(),
        entity_states: [(line, SketchEntityConstraintState::FullyConstrained)]
            .into_iter()
            .collect(),
        wrapped_cylinder: None,
        line_types: Vec::new(),
    };
    let palette = sample_palette();
    let batch = sample_display_batch(
        &[sketch.clone()],
        0.01,
        &palette,
        &ViewportSketchSelection::default(),
    )
    .unwrap();
    assert!(batch.declines.is_empty());
    assert!(!batch.items.is_empty());
    assert_eq!(
        entity_color_for(&sketch, line, false, false, None, &palette, true),
        palette.fully_constrained
    );
    assert_eq!(
        entity_color_for(&sketch, line, true, false, None, &palette, true),
        palette.selected
    );
    sketch
        .entity_states
        .insert(line, SketchEntityConstraintState::Construction);
    let entity = SketchDisplayEntity {
        entity: line,
        construction: true,
        centerline: false,
        primitive: SketchDisplayPrimitive::Curve(vec![[0., 0.], [4., 0.]]),
    };
    assert_eq!(
        entity_line_style_with_override(&sketch, &entity, true, None),
        SketchLineStyle::Dash
    );
    assert_eq!(
        entity_line_width_with_override(&sketch, &entity, true, None),
        1.0
    );
}
