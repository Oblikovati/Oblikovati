// SPDX-License-Identifier: GPL-2.0-only
//! The document windows share the area, and each model stays in view (#4422).

use super::*;
use oblikovati_api::wire::{
    METHOD_CLIENT_GRAPHICS_SET, METHOD_DOCUMENTS_ACTIVATE, METHOD_WORK_PLANES_CREATE,
};
use oblikovati_gui::{GuiShellAction, GuiWindowArrangement, GuiWindowTile};
use oblikovati_viewport::ViewportRuntime;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

const EXTENT: [u32; 2] = [1280, 800];

fn frame(rt: &mut Runtime) -> Vec<GuiWindowTile> {
    let output = rt.step_frame(EXTENT, [1.; 2], 0.016).unwrap();
    assert_eq!(
        rt.frame.tiled_windows.documents().count(),
        output.window_tiles.len()
    );
    output.window_tiles
}

/// Two parts with a block, both fitted to the document area. The second one is in front.
fn two_blocks() -> (Runtime, [u64; 2]) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let documents = ["Left", "Right"].map(|name| {
        author_extruded_part(&mut rt, name, "10 mm");
        frame(&mut rt);
        frame(&mut rt);
        rt.show_all();
        rt.active_document_number().unwrap()
    });
    (rt, documents)
}

fn arrange(rt: &mut Runtime, arrangement: GuiWindowArrangement) -> Vec<GuiWindowTile> {
    rt.shell
        .request_action(GuiShellAction::ArrangeWindows(arrangement));
    frame(rt);
    frame(rt)
}

/// The pixels of a tile that are not background, as `[left, top, right, bottom]`.
fn model_bounds(picture: &oblikovati_gui::GuiAtlas) -> [usize; 4] {
    let width = picture.extent[0] as usize;
    let mut bounds = [usize::MAX, usize::MAX, 0, 0];
    for (row, pixels) in picture.rgba.chunks(width).enumerate() {
        for column in (0..width).filter(|at| pixels[*at] != pixels[0]) {
            bounds = [
                bounds[0].min(column),
                bounds[1].min(row),
                bounds[2].max(column),
                bounds[3].max(row),
            ];
        }
    }
    bounds
}

#[test]
fn four_view_shows_only_the_views_of_the_front_document_in_two_rows() {
    let _guard = lock_gui_runtime();
    let (mut rt, [_, right]) = two_blocks();
    rt.start_command("View.FourView").unwrap();
    frame(&mut rt);
    let tiles = frame(&mut rt);
    assert_eq!(tiles.len(), 4);
    assert!(tiles.iter().all(|tile| tile.document == right));
    let corner = |index: usize| [tiles[index].region[0], tiles[index].region[1]];
    let [perspective, top, front, side] = [0, 1, 2, 3].map(corner);
    assert!(top[0] < perspective[0] && top[1] == perspective[1]);
    assert!(top[0] == front[0] && top[1] < front[1]);
    assert_eq!(side, [perspective[0], front[1]]);
}

#[test]
fn a_model_behind_the_front_window_is_complete_in_its_tile() {
    let _guard = lock_gui_runtime();
    let (mut rt, [left, right]) = two_blocks();
    let tiles = arrange(&mut rt, GuiWindowArrangement::VerticalTile);
    let shown: Vec<_> = tiles
        .iter()
        .map(|it| (it.window, it.needs_picture))
        .collect();
    assert_eq!(shown, [(left, true), (right, false)]);
    assert_complete(&picture_of(&mut rt, &tiles[0]));
}

fn picture_of(rt: &mut Runtime, tile: &GuiWindowTile) -> oblikovati_gui::GuiAtlas {
    let renderer = ViewportRuntime::new(super::model_pictures_tests::viewport_options()).unwrap();
    let state = rt.picture_state(tile).unwrap();
    rt.render_window(&renderer, tile.window, &state).unwrap()
}

/// The model is in the middle of the picture, with background on all sides.
fn assert_complete(picture: &oblikovati_gui::GuiAtlas) {
    let [width, height] = picture.extent.map(|side| side as usize);
    let [low_x, low_y, high_x, high_y] = model_bounds(picture);
    assert!(low_x > 0 && low_y > 0, "{low_x}, {low_y}");
    assert!(
        high_x < width - 1 && high_y < height - 1,
        "{high_x}, {high_y}"
    );
    let middle = (low_x + high_x) / 2;
    assert!(middle.abs_diff(width / 2) < 8, "{middle} of {width}");
}

/// The number of pixels that are different in two pictures of one window.
fn changed(before: &oblikovati_gui::GuiAtlas, after: &oblikovati_gui::GuiAtlas) -> usize {
    assert_eq!(before.extent, after.extent);
    let pairs = before.rgba.iter().zip(after.rgba.iter());
    pairs.filter(|(old, new)| old != new).count()
}

#[test]
fn a_window_behind_the_front_one_shows_its_work_plane_and_its_client_graphics() {
    let _guard = lock_gui_runtime();
    let (mut rt, [left, right]) = two_blocks();
    let tiles = arrange(&mut rt, GuiWindowArrangement::VerticalTile);
    let bare = picture_of(&mut rt, &tiles[0]);
    let activate = |rt: &mut Runtime, id: u64| {
        call_wire(rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": id}));
    };
    activate(&mut rt, left);
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "30 mm"});
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    activate(&mut rt, right);
    let overlay = rt.window_work_overlay(left, 10.).unwrap();
    assert_eq!(overlay.planes.len(), 1, "{overlay:?}");
    let with_plane = picture_of(&mut rt, &tiles[0]);
    let pixels = changed(&bare, &with_plane);
    assert!(pixels > 500, "the work plane changes {pixels} pixels");
    activate(&mut rt, left);
    // Just above the block, in centimeters: farther away it is behind the eye.
    let corners = [-1., -1., 1.2, 3., -1., 1.2, 1., 2., 1.2];
    let mesh = json!({"kind": "triangles", "coordinates": corners});
    let node = json!({"id": "mesh", "primitives": [mesh]});
    let group = json!({"clientId": "fea", "nodes": [node]});
    call_wire(&mut rt, METHOD_CLIENT_GRAPHICS_SET, group);
    activate(&mut rt, right);
    assert_eq!(rt.window_graphics(left).unwrap().len(), 1);
    let pixels = changed(&with_plane, &picture_of(&mut rt, &tiles[0]));
    assert!(pixels > 500, "the graphics change {pixels} pixels");
}

#[test]
fn a_picture_is_rendered_again_only_after_a_change() {
    let _guard = lock_gui_runtime();
    let (mut rt, _) = two_blocks();
    let tiles = arrange(&mut rt, GuiWindowArrangement::HorizontalTile);
    let before = rt.picture_state(&tiles[0]).unwrap();
    rt.workspace.camera_mut().eye = [3., 4., 50.];
    assert!(rt.picture_state(&tiles[0]).unwrap() == before);
    let mut camera = before.camera.clone();
    camera.eye[0] += 1.;
    rt.workspace
        .set_window_camera(tiles[0].window, &camera)
        .unwrap();
    assert!(rt.picture_state(&tiles[0]).unwrap() != before);
}

#[test]
fn restore_all_gives_each_window_its_view_back() {
    let _guard = lock_gui_runtime();
    let (mut rt, windows) = two_blocks();
    let cameras = |rt: &Runtime| windows.map(|id| rt.workspace.window_view(id).unwrap().0);
    let before = cameras(&rt);
    arrange(&mut rt, GuiWindowArrangement::Cascade);
    assert_ne!(cameras(&rt), before);
    assert!(arrange(&mut rt, GuiWindowArrangement::Restored).is_empty());
    for (now, then) in cameras(&rt).iter().zip(&before) {
        let moved = [0, 1, 2].map(|axis| (now.eye[axis] - then.eye[axis]).abs());
        let noise = f64::EPSILON * 1024.;
        assert!(moved.iter().all(|part| *part < noise), "{now:?} {then:?}");
    }
}
