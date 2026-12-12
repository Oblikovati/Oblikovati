// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{GuiExtrudeDirection, GuiExtrudeDistanceValidation, GuiExtrudePreview};
use oblikovati_model::{document_sketch::DocumentSketchId, units::UnitsOfMeasure};
use std::sync::Arc;

#[test]
fn arrowhead_points_along_direction_and_flips_when_reversed() {
    let [apex_pos, left_pos, right_pos] = arrowhead_vertices([0., 0.], [100., 0.], 14.).unwrap();
    assert!(apex_pos[0] > 100. && left_pos[0] < apex_pos[0] && right_pos[0] < apex_pos[0]);
    assert!((left_pos[1] + right_pos[1]).abs() < 1e-4);

    let [apex_neg, left_neg, right_neg] = arrowhead_vertices([0., 0.], [-100., 0.], 14.).unwrap();
    assert!(apex_neg[0] < -100. && left_neg[0] > apex_neg[0] && right_neg[0] > apex_neg[0]);
    assert!(arrowhead_vertices([5., 5.], [5., 5.], 14.).is_none());
}

/// Regression test for #4345: switching Extrude direction to Symmetric or Asymmetric populates
/// `secondary_pixels` and draws both direction arrows without double-locking the foreground
/// ImGui draw list.
#[test]
fn symmetric_and_asymmetric_dual_direction_handles_render_without_double_lock_panic() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 800.];
    ctx.io_mut().display_framebuffer_scale = [1., 1.];
    ctx.fonts().build_rgba32_texture();

    let area = WorkspaceArea {
        left: 260.,
        top: 120.,
        right: 1260.,
        bottom: 760.,
    };
    for direction in [
        GuiExtrudeDirection::Positive,
        GuiExtrudeDirection::Negative,
        GuiExtrudeDirection::Symmetric,
        GuiExtrudeDirection::Asymmetric,
    ] {
        let mut handle = GuiExtrudeHandle::new([[0., 0., 0.], [0., 0., 1.]]);
        handle.pixels = Some([[640, 400], [740, 400]]);
        if matches!(
            direction,
            GuiExtrudeDirection::Symmetric | GuiExtrudeDirection::Asymmetric
        ) {
            handle = handle.with_secondary(Some([[0., 0., 0.], [0., 0., -1.]]));
            handle.secondary_pixels = Some([[640, 400], [540, 400]]);
        }
        let state = GuiCommandState {
            document: Some(7),
            document_generation: Some(3),
            extrude_handle: Some(handle),
            extrude_draft_preview: Some(GuiExtrudePreview {
                generation: Some(3),
                document: 7,
                sketch: DocumentSketchId(1),
                profile: 0,
                additional_profiles: Vec::new(),
                distance: "10 mm".into(),
                second_distance: (direction == GuiExtrudeDirection::Asymmetric)
                    .then(|| "5 mm".into()),
                direction,
                operation: None,
                target_body: None,
                reference_extent: None,
                flip_side_to_cut: false,
                taper: None,
            }),
            extrude_distance_validation: Some(GuiExtrudeDistanceValidation {
                generation: 3,
                document: 7,
                distance: "10 mm".into(),
                second_distance: (direction == GuiExtrudeDirection::Asymmetric)
                    .then(|| "5 mm".into()),
                engineering: Some(GuiParameterEngineering {
                    nominal: Quantity::new(1.0, Dimension::Length),
                    units: Arc::new(UnitsOfMeasure::default()),
                    default_precision: 3,
                }),
                error: None,
            }),
            ..Default::default()
        };
        let ui = ctx.frame();
        let mut widget = DistanceHandle::default();
        ui.window("Extrude").build(|| {
            let _ = widget.draw(ui, &state, area);
        });
        let _ = ctx.render();
    }
}
