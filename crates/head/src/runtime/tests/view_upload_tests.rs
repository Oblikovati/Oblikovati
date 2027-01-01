// SPDX-License-Identifier: GPL-2.0-only
//! The view gets the debug colors of the API (#4405). The other tests read only the kept values,
//! thus they passed while the picture of the desktop did not change.

use super::{super::view_upload::upload_scene, model_pictures_tests::viewport_options, *};
use oblikovati_viewport::{Viewport, ViewportNavigation, ViewportRuntime};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn picture(view: &mut Viewport, rt: &mut Runtime) -> Vec<[u8; 4]> {
    upload_scene(view, rt).unwrap();
    let capture = view.redraw().unwrap();
    capture.rgba.as_chunks::<4>().0.to_vec()
}

fn is_green([red, green, blue, _]: [u8; 4]) -> bool {
    green > 100 && red < 20 && blue < 20
}

fn changed(before: &[[u8; 4]], after: &[[u8; 4]]) -> usize {
    before.iter().zip(after).filter(|(a, b)| a != b).count()
}

#[test]
fn the_debug_colors_of_the_api_are_in_the_picture() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Plate", "10 mm");
    // The scene comes with the first frame.
    rt.step_frame([256, 144], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let renderer = ViewportRuntime::new(viewport_options()).unwrap();
    let mut view = renderer.open_offscreen([256, 144]).unwrap();
    upload_scene(&mut view, &mut rt).unwrap();
    view.navigate(ViewportNavigation::Home { margin: 0.1 })
        .unwrap();
    let usual = picture(&mut view, &mut rt);
    let green = |picture: &[[u8; 4]]| picture.iter().filter(|it| is_green(**it)).count();
    assert_eq!(green(&usual), 0);

    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SET_NORMAL_DEBUG,
        json!({"on": true}),
    );
    let front = green(&picture(&mut view, &mut rt));
    assert!(front > 1000, "{front} green pixels of the front sides");
    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SET_NORMAL_DEBUG,
        json!({"on": false}),
    );
    assert_eq!(changed(&usual, &picture(&mut view, &mut rt)), 0);

    for per_triangle in [false, true] {
        let colors = json!({"on": true, "perTriangle": per_triangle});
        call_wire(&mut rt, METHOD_VIEWPORT_SET_MESH_COLORS, colors);
        let count = changed(&usual, &picture(&mut view, &mut rt));
        assert!(count > 1000, "{count} pixels, perTriangle {per_triangle}");
    }
    let off = json!({"on": false, "perTriangle": false});
    call_wire(&mut rt, METHOD_VIEWPORT_SET_MESH_COLORS, off);
    assert_eq!(changed(&usual, &picture(&mut view, &mut rt)), 0);
}

/// A large mesh takes seconds in the graphics driver, and its triangles are the same after this.
#[test]
fn a_new_feature_name_does_not_upload_the_triangles_again() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Plate", "10 mm");
    rt.sync_display_from_workspace().unwrap();
    assert!(rt.take_scene_dirty(), "the first picture of the part");
    rt.refresh_document_projection();
    let id = rt.frame.projection.browser_features()[0].id;

    call_wire(
        &mut rt,
        "features.rename",
        json!({"id": id, "name": "Base"}),
    );
    assert!(rt.sync_display_from_workspace().unwrap());
    let names = rt.frame.browser_rows.iter().map(|row| row.name.as_str());
    assert!(names.into_iter().any(|name| name == "Base"));
    assert!(!rt.take_scene_dirty());

    let hide = json!({"id": id, "suppressed": true});
    call_wire(&mut rt, "features.setSuppressed", hide);
    rt.sync_display_from_workspace().unwrap();
    assert!(rt.take_scene_dirty(), "the body is not there now");
}
