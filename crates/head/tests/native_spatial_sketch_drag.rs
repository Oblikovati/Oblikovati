// SPDX-License-Identifier: GPL-2.0-only
use super::{
    NativeDesktopOwner, NativeHeadWindow, native_owner,
    scene_tests::{capture_native_scene, open_native_part},
};
use crate::{HeadOptions, HeadWindow, HeadWork, frames::run_frames};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::{
    document_sketch::DocumentSketchId, sketch::SketchEntityId, spatial_sketch::SpatialSketch,
};
use oblikovati_viewport::{
    ViewportButton, ViewportCamera, ViewportCapture, ViewportEvent, ViewportInput, ViewportKey,
};
use std::{path::Path, time::Instant};

const ORIGINAL: [i32; 3] = [-6, -4, 3];
const NEIGHBOR: [i32; 3] = [6, 1, 8];
const MOVE: [i32; 2] = [104, -52];

#[test]
fn spatial_pointer_commits_exactly_once_and_keeps_xyz_and_grab_offset() {
    let temp = tempfile::tempdir().unwrap();
    let mut fixture = Fixture::open(temp.path());
    let point = fixture.add_point(ORIGINAL);
    let _line = fixture.add_connected_line(point, NEIGHBOR);
    let neighbor = fixture.sketch().lines()[0].endpoints[1];
    let initial = fixture.submit_and_capture();
    let generation = fixture.generation();
    let center = fixture.pixel(ORIGINAL.map(f64::from));
    let press = translate(center, [3, -2]);
    let end = translate(press, MOVE);
    let new_center = translate(center, MOVE);
    let segment_midpoint = translate(
        new_center,
        [
            (fixture.pixel(NEIGHBOR.map(f64::from))[0] - new_center[0]) / 2,
            (fixture.pixel(NEIGHBOR.map(f64::from))[1] - new_center[1]) / 2,
        ],
    );

    fixture.input(button(press, true));
    let preview = fixture.move_and_capture(end);
    assert_eq!(fixture.generation(), generation);
    assert_eq!(fixture.position(point), ORIGINAL.map(f64::from));
    assert!(region_changed(&initial, &preview, new_center));
    assert!(region_changed(&initial, &preview, segment_midpoint));

    fixture.input(button(end, false));
    let committed = capture_native_scene(&mut fixture.window);
    let moved_generation = fixture.generation();
    assert_eq!(moved_generation, generation + 1);
    let expected = expected_position(fixture.window.view.camera_state().unwrap(), initial.extent);
    assert_xyz(fixture.position(point), expected);
    assert_eq!(fixture.sketch().lines()[0].endpoints, [point, neighbor]);
    assert!(region_changed(&initial, &committed, new_center));

    fixture.input(button(end, false));
    assert_eq!(fixture.generation(), moved_generation);
    fixture.input(key(ViewportKey::Undo));
    assert_eq!(fixture.position(point), ORIGINAL.map(f64::from));
    assert_eq!(fixture.sketch().lines()[0].endpoints, [point, neighbor]);
    fixture.input(key(ViewportKey::Redo));
    assert_xyz(fixture.position(point), expected);
    fixture.finish();
}

#[test]
fn spatial_pointer_clears_on_cancel_projection_scope_and_document_revision() {
    let temp = tempfile::tempdir().unwrap();
    let mut fixture = Fixture::open(temp.path());
    let point = fixture.add_point(ORIGINAL);
    let initial = fixture.submit_and_capture();
    let original = ORIGINAL.map(f64::from);
    let press = fixture.pixel(original);
    let displacement = [104, 68];
    let end = translate(press, displacement);
    let generation = fixture.generation();
    for cancellation in [
        key(ViewportKey::Cancel),
        ViewportEvent::Focus(false),
        button(press, true),
    ] {
        fixture.input(button(press, true));
        let preview = fixture.move_and_capture(end);
        assert!(region_changed(&initial, &preview, end));
        fixture.input(cancellation);
        assert!(
            !fixture.window.set_spatial_drag_preview(None).unwrap(),
            "native preview survived {cancellation:?}"
        );
        fixture.input(button(end, false));
        assert_eq!(fixture.generation(), generation);
        assert_eq!(fixture.position(point), original);
        let cleared = capture_native_scene(&mut fixture.window);
        assert!(
            region_changed(&preview, &cleared, end),
            "pixels retained after {cancellation:?}, at {end:?}"
        );
        assert!(!region_changed(&initial, &cleared, end));
        if cancellation == ViewportEvent::Focus(false) {
            fixture.input(ViewportEvent::Focus(true));
        }
    }

    fixture.input(button(press, true));
    fixture.input(motion(end));
    fixture
        .window
        .view
        .set_camera(ViewportCamera {
            scale: 31.,
            ..fixture.window.view.camera_state().unwrap()
        })
        .unwrap();
    fixture.input(button(end, false));
    assert_eq!(fixture.generation(), generation);
    assert_eq!(fixture.position(point), original);

    let new_press = fixture.pixel(original);
    fixture.input(button(new_press, true));
    fixture.input(motion(translate(new_press, displacement)));
    fixture.add_point([1, 7, 5]);
    let updated_generation = fixture.generation();
    fixture.input(button(translate(new_press, displacement), false));
    assert_eq!(fixture.generation(), updated_generation);
    assert_eq!(fixture.position(point), original);
    fixture.finish();
}

#[test]
fn spatial_pointer_declines_ambiguous_fixed_and_unpresented_points() {
    let temp = tempfile::tempdir().unwrap();
    let mut fixture = Fixture::open(temp.path());
    let fixed_point = fixture.add_point(ORIGINAL);
    fixture.fix_point(fixed_point);
    let overlapping = fixture.add_point(NEIGHBOR);
    fixture.add_point([NEIGHBOR[0], NEIGHBOR[1], NEIGHBOR[2] + 3]);
    let unpresented = fixture.add_point([1, 7, 5]);
    let fresh_pixel = fixture.pixel([1., 7., 5.]);
    let moved_pixel = translate(fresh_pixel, MOVE);
    let revision = fixture.generation();
    for event in [
        button(fresh_pixel, true),
        motion(moved_pixel),
        button(moved_pixel, false),
    ] {
        fixture.window.inject_viewport_input(event).unwrap();
    }
    fixture.one_frame();
    assert_eq!(fixture.generation(), revision);
    assert_eq!(fixture.position(unpresented), [1., 7., 5.]);

    let ambiguous_pixel = fixture.pixel(NEIGHBOR.map(f64::from));
    fixture.input(button(ambiguous_pixel, true));
    fixture.input(motion(translate(ambiguous_pixel, MOVE)));
    fixture.input(button(translate(ambiguous_pixel, MOVE), false));
    assert_eq!(fixture.generation(), revision);
    assert_eq!(fixture.position(overlapping), NEIGHBOR.map(f64::from));

    let fixed_start = fixture.pixel(ORIGINAL.map(f64::from));
    let fixed_end = translate(fixed_start, MOVE);
    fixture.input(button(fixed_start, true));
    fixture.input(motion(fixed_end));
    fixture.input(button(fixed_end, false));
    assert_eq!(fixture.generation(), revision);
    assert_eq!(fixture.position(fixed_point), ORIGINAL.map(f64::from));
    fixture.finish();
}

struct Fixture {
    owner: NativeDesktopOwner,
    window: NativeHeadWindow,
    document: u64,
}

impl Fixture {
    fn open(directory: &Path) -> Self {
        let window = NativeHeadWindow::open().unwrap();
        let mut owner = native_owner(window.wake.clone()).unwrap();
        let document = open_native_part(&mut owner, &directory.join("spatial-pointer.opd"));
        let mut fixture = Self {
            owner,
            window,
            document,
        };
        fixture.one_frame();
        fixture
            .window
            .view
            .set_camera(ViewportCamera {
                eye: [0., 0., 30.],
                scale: 36.,
                ..Default::default()
            })
            .unwrap();
        fixture.command(GuiSpatialSketchAction::Start);
        fixture
    }

    fn sketch_id(&mut self) -> DocumentSketchId {
        self.owner
            .gui_command_state()
            .unwrap()
            .active_spatial_sketch
            .unwrap()
    }

    fn generation(&self) -> u64 {
        self.owner
            .documents()
            .workspace()
            .session(self.document)
            .unwrap()
            .generation()
    }

    fn command(&mut self, action: GuiSpatialSketchAction) {
        self.owner.spatial_sketch_from_gui(action).unwrap();
        self.one_frame();
    }

    fn add_point(&mut self, xyz: [i32; 3]) -> SketchEntityId {
        self.owner
            .add_spatial_free_point_for_test(self.document, xyz.map(f64::from), false)
    }

    fn add_connected_line(&mut self, start: SketchEntityId, end: [i32; 3]) -> SketchEntityId {
        self.owner
            .add_spatial_connected_line_for_test(self.document, start, end.map(f64::from))
    }

    fn fix_point(&mut self, point: SketchEntityId) {
        self.owner.fix_spatial_point_for_test(self.document, point);
    }

    fn sketch(&mut self) -> SpatialSketch {
        let id = self.sketch_id();
        self.owner
            .documents()
            .workspace()
            .session(self.document)
            .unwrap()
            .snapshot()
            .sketches
            .spatial(id)
            .unwrap()
            .clone()
    }

    fn position(&mut self, point: SketchEntityId) -> [f64; 3] {
        self.sketch().point(point).unwrap().position
    }

    fn pixel(&self, xyz: [f64; 3]) -> [i32; 2] {
        self.window.view.model_pixel(xyz).unwrap()
    }

    fn submit_and_capture(&mut self) -> ViewportCapture {
        self.one_frame();
        capture_native_scene(&mut self.window)
    }

    fn move_and_capture(&mut self, pixel: [i32; 2]) -> ViewportCapture {
        let before = self.window.view.completed_generations().unwrap();
        let started = Instant::now();
        self.input(motion(pixel));
        let submitted = started.elapsed();
        let current = self.window.view.completed_generations().unwrap();
        assert_eq!(current[..3], before[..3]);
        assert!(current[3] > before[3]);
        let capture = self.window.view.capture().unwrap();
        assert_eq!(
            [
                capture.scene_generation,
                capture.camera_generation,
                capture.surface_generation,
                capture.overlay_generation,
            ],
            current
        );
        eprintln!(
            "spatial-pointer software-smoke pixels={:?} input-to-current-submission={submitted:?} input-to-current-readback={:?}",
            capture.extent,
            started.elapsed()
        );
        capture
    }

    fn input(&mut self, event: ViewportEvent) {
        self.window.inject_viewport_input(event).unwrap();
        self.one_frame();
    }

    fn one_frame(&mut self) {
        let summary = run_frames(
            &mut self.window,
            HeadOptions { frames: Some(1) },
            &mut self.owner,
        )
        .unwrap();
        assert_eq!(summary.completed, 1);
    }

    fn finish(mut self) {
        self.owner.finish().unwrap();
        self.window.finish().unwrap();
    }
}

fn expected_position(camera: ViewportCamera, extent: [u32; 2]) -> [f64; 3] {
    let scale = camera.scale / f64::from(extent[1]);
    let [x, y, z] = ORIGINAL.map(f64::from);
    [
        x + f64::from(MOVE[0]) * scale,
        y - f64::from(MOVE[1]) * scale,
        z,
    ]
}

fn assert_xyz(actual: [f64; 3], expected: [f64; 3]) {
    assert!(
        actual
            .into_iter()
            .zip(expected)
            .all(|(left, right)| (left - right).abs() < 1e-8),
        "actual {actual:?}, expected {expected:?}"
    );
}

fn region_changed(previous: &ViewportCapture, current: &ViewportCapture, at: [i32; 2]) -> bool {
    let [x, y] = at.map(|axis| usize::try_from(axis).unwrap());
    assert_eq!(previous.extent, current.extent);
    let [width, height] = current.extent.map(|axis| axis as usize);
    assert!(
        x >= 3 && y >= 3 && x + 3 < width && y + 3 < height,
        "witness {at:?} outside {width}×{height}"
    );
    (y - 3..=y + 3).any(|row| {
        let offset = (row * width + x - 3) * 4;
        previous.rgba[offset..offset + 28] != current.rgba[offset..offset + 28]
    })
}

fn translate(pixel: [i32; 2], delta: [i32; 2]) -> [i32; 2] {
    [pixel[0] + delta[0], pixel[1] + delta[1]]
}

fn button(position: [i32; 2], pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: Default::default(),
    })
}

fn motion(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })
}

fn key(key: ViewportKey) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Key { key, pressed: true })
}
