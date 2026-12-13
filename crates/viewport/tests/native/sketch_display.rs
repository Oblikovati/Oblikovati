// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{
        Sketch2D, SketchEntityId as Id, SketchOffsetSpline2D, SketchPlane, SketchSpline2D,
        SketchSplineKind,
    },
};
use oblikovati_viewport::{ViewportNavigation, ViewportSketchDisplay};
#[path = "block_display.rs"]
mod block_display;
#[path = "sketch_text_display.rs"]
mod sketch_text_display;
pub(super) fn packet() -> ViewportSketchDisplay {
    let mut geometry = Sketch2D::default();
    for (id, point) in [(100, [-5., 0.]), (101, [5., 0.]), (102, [0., 0.])] {
        geometry.add_defining_point(Id(id), point).unwrap();
    }
    geometry.add_line(Id(1), [Id(100), Id(101)]).unwrap();
    geometry.add_circle(Id(2), Id(102), 3.).unwrap();
    geometry.add_point(Id(3), [0., 5.]).unwrap();
    ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry,
        blocks: vec![],
        curvature: Vec::new(),
        line_color: None,
        entity_states: Default::default(),
        wrapped_cylinder: None,
    }
}
pub(super) fn open_display(title: &str) -> (ViewportRuntime, Viewport) {
    let runtime = ViewportRuntime::new(Default::default()).unwrap();
    let mut view = runtime.open_document_window(title, [320, 240]).unwrap();
    view.submit(&ViewportScene {
        background: [0.; 3],
        triangles: vec![],
    })
    .unwrap();
    (runtime, view)
}
pub(super) fn close_display(runtime: &ViewportRuntime, view: &mut Viewport) {
    view.close();
    assert!(view.set_sketch_display(&[]).is_err());
    assert!(view.sketch_display_declines().is_err());
    assert!(runtime.validation_errors().unwrap().is_empty());
}
#[test]
fn committed_geometry_survives_preview_clear_and_reports_local_failures() {
    let (runtime, mut view) = open_display("Committed sketch");
    let packet = packet();
    assert!(
        view.set_sketch_display(std::slice::from_ref(&packet))
            .unwrap()
    );
    let baseline = view.redraw().unwrap();
    verify_standalone_point(&view, &baseline);
    let pixels = baseline.rgba.as_chunks::<4>().0;
    assert!(pixels.iter().filter(|pixel| pixel[0] > 100).count() > 50);
    assert!(view.sketch_display_declines().unwrap().is_empty());
    verify_cache_and_preview(&mut view, &packet, &baseline);
    verify_local_decline(&mut view, packet, &baseline);
    view.set_sketch_display(&[]).unwrap();
    assert_black(&view.redraw().unwrap());
    close_display(&runtime, &mut view);
}
#[test]
fn curvature_overlay_updates_and_clears_without_changing_the_sketch() {
    let (runtime, mut view) = open_display("Curvature display");
    let mut source = packet();
    view.set_sketch_display(std::slice::from_ref(&source))
        .unwrap();
    let baseline = view.redraw().unwrap();
    source
        .curvature
        .push(oblikovati_viewport::ViewportSketchCurvature {
            entity: Id(2),
            intervals: 16,
            envelope_ratio: 0.25,
        });
    view.set_sketch_display(std::slice::from_ref(&source))
        .unwrap();
    let sparse = view.redraw().unwrap();
    assert_ne!(baseline.rgba, sparse.rgba);
    assert!(view.sketch_display_declines().unwrap().is_empty());
    source.curvature[0].intervals = 32;
    view.set_sketch_display(std::slice::from_ref(&source))
        .unwrap();
    assert_ne!(sparse.rgba, view.redraw().unwrap().rgba);
    source.curvature[0].envelope_ratio = 1.5;
    view.set_sketch_display(std::slice::from_ref(&source))
        .unwrap();
    assert_eq!(view.sketch_display_declines().unwrap()[0].entity, Id(2));
    assert_eq!(baseline.rgba, view.redraw().unwrap().rgba);
    source.curvature.clear();
    view.set_sketch_display(&[source]).unwrap();
    assert_eq!(baseline.rgba, view.redraw().unwrap().rgba);
    close_display(&runtime, &mut view);
}
fn verify_cache_and_preview(
    view: &mut Viewport,
    packet: &ViewportSketchDisplay,
    baseline: &ViewportCapture,
) {
    assert!(
        !view
            .set_sketch_display(std::slice::from_ref(packet))
            .unwrap()
    );
    assert_eq!(view.capture().unwrap(), *baseline);
    let preview = super::sketch_preview::packet();
    view.set_sketch_preview(Some(&preview)).unwrap();
    assert_ne!(view.redraw().unwrap().rgba, baseline.rgba);
    view.set_sketch_preview(None).unwrap();
    assert_eq!(view.redraw().unwrap().rgba, baseline.rgba);
}
fn verify_local_decline(
    view: &mut Viewport,
    mut packet: ViewportSketchDisplay,
    baseline: &ViewportCapture,
) {
    packet.geometry.add_line(Id(4), [Id(100); 2]).unwrap();
    view.set_sketch_display(&[packet]).unwrap();
    let declines = view.sketch_display_declines().unwrap();
    assert_eq!(declines.len(), 1);
    assert_eq!(
        (declines[0].sketch, declines[0].entity),
        (DocumentSketchId(1), Id(4))
    );
    assert_eq!(view.redraw().unwrap().rgba, baseline.rgba);
}
#[test]
fn committed_sketches_participate_in_fit_and_resample_after_zoom_resize() {
    let (runtime, mut view) = open_display("Sketch fit");
    view.set_sketch_display(&[with_origin(packet(), [1000., 0., 0.])])
        .unwrap();
    view.navigate(ViewportNavigation::Fit { margin: 0.1 })
        .unwrap();
    let center = view.sketch_pixel(SketchPlane::xy(), [1000., 0.]).unwrap();
    assert!(
        (0..320).contains(&center[0]) && (0..240).contains(&center[1]),
        "{center:?}"
    );
    verify_preview_excluded_from_sketch_fit(&mut view);
    verify_zoom_resize(&mut view);
    close_display(&runtime, &mut view);
}
fn verify_preview_excluded_from_sketch_fit(view: &mut Viewport) {
    let fitted = view.camera_state().unwrap();
    view.set_sketch_preview(Some(&super::sketch_preview::packet()))
        .unwrap();
    view.navigate(ViewportNavigation::Fit { margin: 0.1 })
        .unwrap();
    assert_eq!(view.camera_state().unwrap(), fitted);
    view.set_sketch_preview(None).unwrap();
}
fn verify_zoom_resize(view: &mut Viewport) {
    let before = view.redraw().unwrap();
    view.navigate(ViewportNavigation::Zoom {
        factor: 2.,
        anchor: None,
    })
    .unwrap();
    let zoomed = view.redraw().unwrap();
    assert!(zoomed.overlay_generation > before.overlay_generation);
    super::resize_native(view, [400, 300]);
    let resized = view.redraw().unwrap();
    assert!(resized.overlay_generation > zoomed.overlay_generation);
}
fn verify_standalone_point(view: &Viewport, capture: &ViewportCapture) {
    let [x, y] = view.sketch_pixel(SketchPlane::xy(), [0., 5.]).unwrap();
    let lit = (-5..=5)
        .flat_map(|dy| (-5..=5).map(move |dx| (x + dx, y + dy)))
        .filter(|(x, y)| {
            capture.rgba[(*y as usize * capture.extent[0] as usize + *x as usize) * 4] > 100
        })
        .count();
    assert!(lit > 2, "standalone marker absent at {x},{y}");
}
#[test]
fn unrenderable_positions_are_named_and_do_not_keep_old_geometry() {
    let (runtime, mut view) = open_display("Sketch render decline");
    let packet = packet();
    view.set_sketch_display(std::slice::from_ref(&packet))
        .unwrap();
    view.redraw().unwrap();
    view.set_sketch_display(&[with_origin(packet, [f64::MAX, 0., 0.])])
        .unwrap();
    let declines = view.sketch_display_declines().unwrap();
    assert_eq!(declines.len(), 4);
    assert!(declines.iter().all(|decline| decline.cause.contains("f32")));
    assert_black(&view.redraw().unwrap());
    close_display(&runtime, &mut view);
}
fn with_origin(mut packet: ViewportSketchDisplay, origin: [f64; 3]) -> ViewportSketchDisplay {
    packet.plane =
        SketchPlane::new(origin, [1., 0., 0.], [0., 1., 0.], Default::default()).unwrap();
    packet
}
fn assert_black(capture: &ViewportCapture) {
    assert!(
        capture
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel == &[0, 0, 0, 255])
    );
}
#[test]
fn committed_line_roles_use_native_dash_patterns() {
    let (runtime, mut view) = open_display("Sketch line styles");
    let mut packet = packet();
    let solid = display_lit_count(&mut view, &packet);
    packet
        .geometry
        .set_curve_construction(&[Id(1)], true)
        .unwrap();
    let dashed = display_lit_count(&mut view, &packet);
    packet.geometry.set_line_centerline(Id(1), true).unwrap();
    let axis = display_lit_count(&mut view, &packet);
    assert!(
        dashed > 0 && dashed < solid && axis > 0 && axis < solid,
        "solid {solid}, dash {dashed}, axis {axis}"
    );
    close_display(&runtime, &mut view);
}
fn display_lit_count(view: &mut Viewport, packet: &ViewportSketchDisplay) -> usize {
    view.set_sketch_display(std::slice::from_ref(packet))
        .unwrap();
    let capture = view.redraw().unwrap();
    horizontal_lit_count(view, &capture)
}
fn horizontal_lit_count(view: &Viewport, capture: &ViewportCapture) -> usize {
    let [left, y] = view.sketch_pixel(SketchPlane::xy(), [-2., 0.]).unwrap();
    let [right, _] = view.sketch_pixel(SketchPlane::xy(), [2., 0.]).unwrap();
    (left..right)
        .filter(|x| {
            (-1..=1).any(|dy| {
                capture.rgba[((y + dy) as usize * capture.extent[0] as usize + *x as usize) * 4]
                    > 100
            })
        })
        .count()
}

#[test]
fn constructed_spline_and_signed_offset_reach_native_pixels() {
    let (runtime, mut view) = open_display("Constructed spline offset");
    let mut packet = spline_packet();
    view.set_sketch_display(std::slice::from_ref(&packet))
        .unwrap();
    assert!(view.sketch_display_declines().unwrap().is_empty());
    let parent = complete_surface_frame(&mut view);
    await_presented_pixels(&view, &parent);
    assert!(lit_near(&view, &parent, [0., 0.]));
    assert!(!lit_near(&view, &parent, [0., 1.]));
    packet
        .geometry
        .add_offset_spline(SketchOffsetSpline2D::new(Id(2), Id(1), 1.).unwrap())
        .unwrap();
    view.set_sketch_display(&[packet]).unwrap();
    assert!(view.sketch_display_declines().unwrap().is_empty());
    let with_offset = complete_surface_frame(&mut view);
    await_presented_pixels(&view, &with_offset);
    assert!(lit_near(&view, &with_offset, [0., 1.]));
    assert!(lit_near(&view, &with_offset, [0., 0.]));
    close_display(&runtime, &mut view);
}

fn spline_packet() -> ViewportSketchDisplay {
    let mut geometry = Sketch2D::default();
    geometry.add_defining_point(Id(100), [-3., 0.]).unwrap();
    geometry.add_defining_point(Id(101), [3., 0.]).unwrap();
    geometry
        .add_spline(
            SketchSpline2D::new(
                Id(1),
                vec![Id(100), Id(101)],
                false,
                SketchSplineKind::Control,
            )
            .unwrap(),
        )
        .unwrap();
    ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry,
        blocks: vec![],
        curvature: Vec::new(),
        line_color: None,
        entity_states: Default::default(),
        wrapped_cylinder: None,
    }
}

fn lit_near(view: &Viewport, capture: &ViewportCapture, position: [f64; 2]) -> bool {
    let [x, y] = view.sketch_pixel(SketchPlane::xy(), position).unwrap();
    (-2..=2).any(|dy| {
        (-2..=2).any(|dx| {
            let at = ((y + dy) as usize * capture.extent[0] as usize + (x + dx) as usize) * 4;
            capture.rgba[at] > 100
        })
    })
}

#[test]
fn fit_bounds_follow_displayed_sketch_geometry_and_clear_with_it() {
    let (runtime, mut view) = open_display("Sketch fit bounds");
    assert!(
        view.fit_visible_bounds().is_err(),
        "empty display has no fit bounds"
    );
    assert_eq!(view.visible_presentation_bounds().unwrap(), None);
    view.set_sketch_display(&[packet()]).unwrap();
    let bounds = view.fit_visible_bounds().unwrap();
    assert_eq!(view.visible_presentation_bounds().unwrap(), Some(bounds));
    assert!(
        bounds[0][0] <= -5. && bounds[1][0] >= 5.,
        "bounds {bounds:?}"
    );
    assert!(bounds[1][1] >= 3., "bounds {bounds:?}");
    let preview = oblikovati_viewport::ViewportSketchPreview::Recipe {
        solve_options: Default::default(),
        plane: SketchPlane::xy(),
        recipe: oblikovati_model::sketch::SketchPlacementRecipe::straight_slot(
            [[6., 0.], [8., 0.]],
            4.,
        )
        .unwrap(),
    };
    view.set_sketch_preview(Some(&preview)).unwrap();
    let before = view.redraw().unwrap();
    assert_eq!(
        view.fit_visible_bounds().unwrap(),
        bounds,
        "preview must not affect Fit bounds"
    );
    assert_eq!(view.visible_presentation_bounds().unwrap(), Some(bounds));
    let after = view.redraw().unwrap();
    assert_eq!(after.rgba, before.rgba, "the preview must remain displayed");
    view.set_sketch_preview(None).unwrap();
    view.set_sketch_display(&[]).unwrap();
    assert_eq!(view.visible_presentation_bounds().unwrap(), None);
    assert!(
        view.fit_visible_bounds().is_err(),
        "cleared display has no fit bounds"
    );
    close_display(&runtime, &mut view);
}

#[test]
fn visible_sketch_bounds_exclude_solid_and_datum_geometry() {
    let (runtime, mut view) = open_display("Pure sketch bounds");
    assert_eq!(view.visible_sketch_bounds().unwrap(), None);
    let solid = oblikovati_viewport::ViewportScene {
        background: [0.1, 0.1, 0.1],
        triangles: vec![oblikovati_viewport::ViewportTriangle {
            face_index: None,
            positions: [[-50., -50., -100.], [50., -50., -100.], [0., 50., -100.]],
            normals: None,
            color: [0.7, 0.7, 0.7, 1.],
        }],
    };
    view.submit(&solid).unwrap();
    assert_eq!(
        view.visible_sketch_bounds().unwrap(),
        None,
        "solid-only scene has no sketch bounds"
    );
    view.set_sketch_display(&[packet()]).unwrap();
    let sketch_bounds = view
        .visible_sketch_bounds()
        .unwrap()
        .expect("displayed sketch must report bounds");
    assert!(
        sketch_bounds[0][2] >= -1e-6 && sketch_bounds[1][2] <= 1e-6,
        "pure sketch bounds must exclude solid Z=-100, got {sketch_bounds:?}"
    );
    assert!(
        sketch_bounds[0][0] >= -6. && sketch_bounds[1][0] <= 6.,
        "pure sketch bounds must exclude solid X=+/-50, got {sketch_bounds:?}"
    );
    view.set_sketch_display(&[]).unwrap();
    assert_eq!(
        view.visible_sketch_bounds().unwrap(),
        None,
        "clearing sketch must clear pure sketch bounds even while solid remains"
    );
    close_display(&runtime, &mut view);
}
