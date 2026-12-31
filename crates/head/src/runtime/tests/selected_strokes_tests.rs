// SPDX-License-Identifier: GPL-2.0-only
use crate::runtime::{
    DesktopRuntime,
    model_selection::ClickMode,
    selected_strokes::HELIX_AXIS_KEY,
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, runtime_over_box},
    },
};
use oblikovati_api::{
    types::Rgba,
    wire::{METHOD_SKETCH3_D_ADD_ENTITY, METHOD_SKETCH3_D_SET_SPLINE_HANDLE},
};
use oblikovati_command_core::{SketchLineStyle, SketchOverlayPalette, SketchRenderPrimitive};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
type Look = (Rgba, SketchLineStyle, f64);

/// An open 3D sketch with one line beside the box.
fn runtime_with_line() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let line =
        json!({"sketchIndex": 0, "kind": "line", "points": [[4.0, -1.0, 0.0], [4.0, 2.0, 0.0]]});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, line);
    frame(&mut rt);
    rt
}

fn click(rt: &mut Runtime, at: [f64; 3]) {
    let at = rt.view_pixel(at).expect("pixel");
    rt.select_in_spatial_sketch(at, ClickMode::Keep)
        .expect("click");
}

/// The look of the only 3D stroke, and the number of outline lines over it.
fn shown(rt: &mut Runtime) -> (Look, usize) {
    let outlines = rt.take_work_overlay().map_or(0, |it| it.lines.len());
    rt.sync_display_from_workspace().expect("strokes");
    let source = rt.take_sketch_overlay().flatten().expect("strokes");
    let batch = source.sample_display(0.01, &SketchOverlayPalette::dark_default());
    let look = batch
        .expect("strokes")
        .items
        .into_iter()
        .find_map(|item| match item.primitive {
            SketchRenderPrimitive::Paths3D {
                color,
                line_style,
                width,
                ..
            } => Some((color, line_style, width)),
            _ => None,
        });
    (look.expect("the line"), outlines)
}

#[test]
fn a_selected_usual_curve_keeps_its_stroke_below_a_full_outline() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    click(&mut rt, [4.0, 1.2, 0.0]);
    assert_eq!(rt.selected_model_items().len(), 1);
    let usual = SketchOverlayPalette::dark_default().geometry;
    assert_eq!(shown(&mut rt), ((usual, SketchLineStyle::Solid, 1.0), 1));
}

#[test]
fn a_selected_construction_curve_has_dashes_in_the_color_of_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    click(&mut rt, [4.0, 1.2, 0.0]);
    rt.start_command("Sketch3D.Construction")
        .expect("construction");
    frame(&mut rt);
    let own = SketchOverlayPalette::dark_default().construction;
    // The new look stays visible until the selection changes.
    assert_eq!(shown(&mut rt), ((own, SketchLineStyle::Dash, 1.0), 0));

    assert!(rt.clear_model_selection());
    assert!(rt.take_sketch_overlay().is_none(), "the look is the same");

    click(&mut rt, [4.0, 1.2, 0.0]);
    let blue = rt.outline_color().expect("a color");
    assert_eq!(shown(&mut rt), ((blue, SketchLineStyle::Dash, 3.0), 0));
}

/// An interpolation spline whose first point has a handle parallel to Z.
fn runtime_with_handle() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let points = json!([[4.0, 0.0, 0.0], [5.0, 1.0, 0.0], [6.0, 0.0, 0.0]]);
    let spline = json!({"sketchIndex": 0, "kind": "spline", "points": points});
    let spline = call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, spline);
    let handle = json!({
        "sketchIndex": 0, "spline": spline["entityId"], "fitPointIndex": 0, "active": true,
        "tangent": [0.0, 1.0, 0.0], "weight": 1.0
    });
    call_wire(&mut rt, METHOD_SKETCH3_D_SET_SPLINE_HANDLE, handle);
    frame(&mut rt);
    rt
}

/// The color of the only dashed stroke.
fn color_of_dashes(rt: &mut Runtime) -> Rgba {
    color_of(rt, SketchLineStyle::Dash)
}

/// The color of the only stroke with the line type `wanted`.
fn color_of(rt: &mut Runtime, wanted: SketchLineStyle) -> Rgba {
    let strokes = strokes_of(rt).into_iter();
    let mut colors = strokes.filter(|(style, _)| *style == wanted);
    colors.next().expect("the stroke").1
}

/// The line type and the color of each stroke. The runtime gives them only after a change.
fn strokes_of(rt: &mut Runtime) -> Vec<(SketchLineStyle, Rgba)> {
    rt.sync_display_from_workspace().expect("strokes");
    let source = rt.take_sketch_overlay().flatten().expect("strokes");
    let batch = source.sample_display(0.01, &SketchOverlayPalette::dark_default());
    let items = batch.expect("strokes").items.into_iter();
    let looks = items.filter_map(|item| match item.primitive {
        SketchRenderPrimitive::Paths3D {
            color, line_style, ..
        } => Some((line_style, color)),
        _ => None,
    });
    looks.collect()
}

/// A click found the handle, but the view did not show it (#4430).
#[test]
fn a_spline_handle_is_visible_and_has_the_color_of_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_handle();
    let usual = SketchOverlayPalette::dark_default().geometry;
    assert_eq!(color_of_dashes(&mut rt), usual);

    click(&mut rt, [4.0, -0.7, 0.0]);
    assert_eq!(rt.selected_model_items().len(), 1);
    let blue = rt.outline_color().expect("a color");
    assert_eq!(color_of_dashes(&mut rt), blue);
}

/// The colors of the axis and of the curve of the only helix.
fn helix_colors(rt: &mut Runtime) -> [Rgba; 2] {
    rt.sync_display_from_workspace().expect("strokes");
    let source = rt.take_sketch_overlay().flatten().expect("strokes");
    let batch = source.sample_display(0.01, &SketchOverlayPalette::dark_default());
    let paths = batch.expect("strokes").items.into_iter();
    let mut strokes: Vec<_> = paths
        .filter_map(|item| match item.primitive {
            SketchRenderPrimitive::Paths3D { paths, color, .. } => Some((paths[0].len(), color)),
            _ => None,
        })
        .collect();
    strokes.sort_by_key(|(points, _)| *points);
    let [axis, curve] = <[_; 2]>::try_from(strokes).expect("an axis and a curve");
    assert_eq!(axis.0, 2);
    [axis.1, curve.1]
}

/// The axis has the entity key of its helix, thus a selected axis had its usual color (#4430).
#[test]
fn only_the_axis_of_a_helix_gets_the_color_when_the_axis_is_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let helix = json!({
        "sketchIndex": 0, "kind": "helical", "points": [[4.0, 0.0, 0.0]], "axis": [0.0, 0.0, 1.0],
        "radius": "5 mm", "mode": "pitchRevolution", "pitch": "10 mm", "revolutions": 1.0
    });
    let helix = call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, helix);
    frame(&mut rt);
    let palette = SketchOverlayPalette::dark_default();
    let usual = [palette.construction, palette.geometry];
    assert_eq!(helix_colors(&mut rt), usual);
    let axis = format!("{HELIX_AXIS_KEY}{}", helix["entityId"]);
    rt.click_model_item(axis, ClickMode::Keep);
    let selected = rt.outline_color().expect("a color");
    let [_, curve] = usual;
    assert_eq!(helix_colors(&mut rt), [selected, curve]);
}

/// The stroke of the polygon had no key, thus a selected polygon had its usual color (#4430).
#[test]
fn a_selected_control_polygon_has_the_color_and_its_spline_does_not() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let points = json!([[4.0, 0.0, 0.0], [5.0, 3.0, 0.0], [6.0, 0.0, 0.0]]);
    let spline = json!({"sketchIndex": 0, "kind": "controlPointSpline", "points": points});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, spline);
    frame(&mut rt);
    let palette = SketchOverlayPalette::dark_default();
    assert_eq!(
        color_of(&mut rt, SketchLineStyle::Dot),
        palette.construction
    );
    click(&mut rt, [4.5, 1.5, 0.0]);
    let selected = rt.outline_color().expect("a color");
    let strokes = strokes_of(&mut rt);
    assert!(
        strokes.contains(&(SketchLineStyle::Dot, selected)),
        "{strokes:?}"
    );
    assert!(
        strokes.contains(&(SketchLineStyle::Solid, palette.geometry)),
        "{strokes:?}"
    );
}
