// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::sketch::{SketchPlacementRecipe, SketchPlane};
use oblikovati_model::sketch_presentation::ViewportSketchPreview;
pub(super) fn packet() -> ViewportSketchPreview {
    ViewportSketchPreview::Recipe {
        solve_options: Default::default(),
        plane: SketchPlane::xy(),
        recipe: SketchPlacementRecipe::straight_slot([[-5., 0.], [5., 0.]], 4.).unwrap(),
    }
}
#[test]
fn native_sketch_preview_draws_clears_and_keeps_model_generation() {
    let runtime = ViewportRuntime::new(Default::default()).unwrap();
    let mut view = runtime
        .open_document_window("Slot preview", [320, 240])
        .unwrap();
    view.submit(&ViewportScene {
        background: [0.; 3],
        triangles: vec![],
    })
    .unwrap();
    let baseline = view.redraw().unwrap();
    let packet = packet();
    assert!(view.set_sketch_preview(Some(&packet)).unwrap());
    assert!(view.capture().is_err());
    let drawn = view.redraw().unwrap();
    assert_eq!(drawn.scene_generation, baseline.scene_generation);
    assert!(drawn.overlay_generation > baseline.overlay_generation);
    assert!(
        drawn
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .zip(baseline.rgba.as_chunks::<4>().0)
            .filter(|(pixel, background)| pixel != background)
            .count()
            > 50
    );
    assert!(!view.set_sketch_preview(Some(&packet)).unwrap());
    assert_eq!(view.capture().unwrap(), drawn);
    verify_line_styles(&view, &drawn, &baseline);
    verify_invalid_and_resize(&mut view, &packet);
    assert!(view.set_sketch_preview(None).unwrap());
    assert!(!view.set_sketch_preview(None).unwrap());
    let cleared = view.redraw().unwrap();
    assert_eq!(
        cleared.rgba,
        [0, 0, 0, 255].repeat(cleared.extent[0] as usize * cleared.extent[1] as usize)
    );
    view.close();
    assert!(view.set_sketch_preview(None).is_err());
    assert!(runtime.validation_errors().unwrap().is_empty());
}
fn verify_invalid_and_resize(view: &mut Viewport, packet: &ViewportSketchPreview) {
    let mut invalid = packet.clone();
    recipe_parts(&mut invalid).0.points[0][0] = f64::NAN;
    assert!(view.set_sketch_preview(Some(&invalid)).is_err());
    assert!(!view.set_sketch_preview(Some(packet)).unwrap());
    resize_native(view, [400, 300]);
    assert!(view.set_sketch_preview(Some(packet)).unwrap());
    view.redraw().unwrap();
}

fn verify_line_styles(view: &Viewport, capture: &ViewportCapture, baseline: &ViewportCapture) {
    let [left, y] = view
        .sketch_pixel(oblikovati_viewport::ViewportPlaneFrame::xy(), [-4., 0.])
        .unwrap();
    let [right, _] = view
        .sketch_pixel(oblikovati_viewport::ViewportPlaneFrame::xy(), [4., 0.])
        .unwrap();
    let lit: Vec<_> = (left..right)
        .map(|x| (-1..=1).any(|dy| pixel_changed(capture, baseline, x, y + dy)))
        .collect();
    assert!(lit.iter().any(|lit| *lit), "construction line absent");
    assert!(
        lit.iter().any(|lit| !*lit),
        "construction line lacks native dashes"
    );
    let [_, y] = view
        .sketch_pixel(oblikovati_viewport::ViewportPlaneFrame::xy(), [0., 2.])
        .unwrap();
    assert!(
        (left..right).all(|x| (-1..=1).any(|dy| pixel_changed(capture, baseline, x, y + dy))),
        "boundary line has gaps"
    );
}

fn pixel_changed(capture: &ViewportCapture, baseline: &ViewportCapture, x: i32, y: i32) -> bool {
    let offset = (y as usize * capture.extent[0] as usize + x as usize) * 4;
    capture.rgba[offset..offset + 4] != baseline.rgba[offset..offset + 4]
}

#[test]
fn preview_resamples_after_zoom_and_never_changes_fit_bounds() {
    for recipe in [
        SketchPlacementRecipe::straight_slot([[-500., 0.], [500., 0.]], 50.).unwrap(),
        SketchPlacementRecipe::point([500., 500.]).unwrap(),
    ] {
        let mut preview = packet();
        *recipe_parts(&mut preview).0 = recipe;
        verify_preview_fit_and_zoom(preview);
    }
    verify_preview_fit_and_zoom(resolved_circle_packet());
}
fn verify_preview_fit_and_zoom(preview: ViewportSketchPreview) {
    use oblikovati_viewport::ViewportNavigation;
    let runtime = ViewportRuntime::new(Default::default()).unwrap();
    let mut view = runtime
        .open_window("Preview fit bounds", [320, 240])
        .unwrap();
    view.submit(&scene()).unwrap();
    let initial = view.camera_state().unwrap();
    view.navigate(ViewportNavigation::Fit { margin: 0.1 })
        .unwrap();
    let expected = view.camera_state().unwrap();
    view.set_camera(initial).unwrap();
    view.set_sketch_preview(Some(&preview)).unwrap();
    view.navigate(ViewportNavigation::Fit { margin: 0.1 })
        .unwrap();
    assert_eq!(view.camera_state().unwrap(), expected);
    let before = view.redraw().unwrap();
    view.navigate(ViewportNavigation::Zoom {
        factor: 2.,
        anchor: None,
    })
    .unwrap();
    let after = view.redraw().unwrap();
    assert!(after.overlay_generation > before.overlay_generation);
    assert_eq!(after.scene_generation, before.scene_generation);
    let mut invalid = packet();
    *recipe_parts(&mut invalid).2 = SketchPlane::new(
        [f64::MAX, 0., 0.],
        [1., 0., 0.],
        [0., 1., 0.],
        Default::default(),
    )
    .unwrap();
    assert!(
        view.set_sketch_preview(Some(&invalid))
            .unwrap_err()
            .contains("f32")
    );
    assert_eq!(view.capture().unwrap(), after);
    view.close();
    assert!(runtime.validation_errors().unwrap().is_empty());
}

#[test]
fn changing_only_preview_solver_policy_invalidates_the_cached_geometry() {
    let runtime = ViewportRuntime::new(Default::default()).unwrap();
    let mut view = runtime.open_window("Arc solve policy", [320, 240]).unwrap();
    view.submit(&ViewportScene {
        background: [0.; 3],
        triangles: vec![],
    })
    .unwrap();
    let mut packet = packet();
    *recipe_parts(&mut packet).0 =
        SketchPlacementRecipe::arc([0., 0.], [[5., 0.], [0., 2.]], true).unwrap();
    assert!(view.set_sketch_preview(Some(&packet)).unwrap());
    let accepted = packet.clone();
    recipe_parts(&mut packet).1.max_iterations = 1;
    let error = view.set_sketch_preview(Some(&packet)).unwrap_err();
    assert!(error.contains("IterationLimit"), "{error}");
    assert!(!view.set_sketch_preview(Some(&accepted)).unwrap());
    view.close();
    assert!(runtime.validation_errors().unwrap().is_empty());
}

pub(super) fn recipe_parts(
    packet: &mut ViewportSketchPreview,
) -> (
    &mut SketchPlacementRecipe,
    &mut oblikovati_solve::nonlinear::SolveOptions,
    &mut SketchPlane,
) {
    match packet {
        ViewportSketchPreview::Recipe {
            recipe,
            solve_options,
            plane,
        } => (recipe, solve_options, plane),
        _ => panic!("expected a standalone recipe fixture"),
    }
}

fn resolved_circle_packet() -> ViewportSketchPreview {
    use oblikovati_model::sketch::{Sketch2D, SketchEntityId as Id};
    let mut geometry = Sketch2D::default();
    geometry.add_point(Id(1), [500.0, 500.0]).unwrap();
    geometry.add_circle(Id(2), Id(1), 50.0).unwrap();
    ViewportSketchPreview::Resolved {
        plane: SketchPlane::xy(),
        geometry: Box::new(geometry),
        members: vec![Id(1), Id(2)],
    }
}
