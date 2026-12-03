// SPDX-License-Identifier: GPL-2.0-only
use super::{TestOwner, create, owner};
use crate::{HeadPresentation, HeadWindow, HeadWork};
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialSketchPoint;
use oblikovati_viewport::{
    ViewportButton, ViewportCamera, ViewportEvent, ViewportInput, ViewportSpatialPreview,
};
use std::{cell::Cell, time::Duration};

#[test]
fn spatial_pointer_release_refuses_resize_while_clearing_preview() {
    check_interrupted_release(Resize::Clear, 0);
}

#[test]
fn spatial_pointer_release_refuses_projection_invalidated_by_ray() {
    check_interrupted_release(Resize::Ray, 1);
}

#[test]
fn spatial_pointer_release_observes_pending_resize_after_ray() {
    check_interrupted_release(Resize::PendingRay, 1);
}

#[test]
fn spatial_pointer_direct_drag_commits_and_undoes_and_yields_to_active_tools() {
    let (mut owner, wake) = owner();
    let document = create(&mut owner, &wake);
    let point = create_point(&mut owner, document);
    let before_gen = generation(&owner, document);
    let mut window = ResizingWindow::new(point);

    // Drag a free point in ready mode -> commits one history step.
    pointer(&mut owner, &mut window, press([0, 0], true));
    pointer(&mut owner, &mut window, motion([4, 7]));
    assert!(window.preview);
    assert_eq!(generation(&owner, document), before_gen);
    pointer(&mut owner, &mut window, press([8, 11], false));
    assert!(!window.preview);
    assert_eq!(generation(&owner, document), before_gen + 1);
    assert_eq!(point_position(&owner, document, point.id), [8., 11., 0.]);

    // Undo and redo restore and reapply the direct drag.
    owner
        .process_window_inputs(
            &[ViewportEvent::Input(ViewportInput::Key {
                key: oblikovati_viewport::ViewportKey::Undo,
                pressed: true,
            })],
            &window,
        )
        .unwrap();
    assert_eq!(point_position(&owner, document, point.id), [0., 0., 0.]);
    owner
        .process_window_inputs(
            &[ViewportEvent::Input(ViewportInput::Key {
                key: oblikovati_viewport::ViewportKey::Redo,
                pressed: true,
            })],
            &window,
        )
        .unwrap();
    assert_eq!(point_position(&owner, document, point.id), [8., 11., 0.]);

    // When a drawing tool (3D Line) is active, direct point dragging must not intercept.
    owner
        .spatial_sketch_from_gui(GuiSpatialSketchAction::StartLine)
        .unwrap();
    let active_tool_gen = generation(&owner, document);
    pointer(&mut owner, &mut window, press([8, 11], true));
    pointer(&mut owner, &mut window, motion([14, 19]));
    assert!(!window.preview);
    pointer(&mut owner, &mut window, press([14, 19], false));
    assert_eq!(generation(&owner, document), active_tool_gen);
    assert_eq!(point_position(&owner, document, point.id), [8., 11., 0.]);
}

fn check_interrupted_release(resize: Resize, expected_release_rays: usize) {
    let (mut owner, wake) = owner();
    let document = create(&mut owner, &wake);
    let point = create_point(&mut owner, document);
    let before_gen = generation(&owner, document);
    let mut window = ResizingWindow::new(point);
    pointer(&mut owner, &mut window, press([0, 0], true));
    pointer(&mut owner, &mut window, motion([4, 7]));
    assert!(window.preview);

    let rays_before_release = window.rays.get();
    window.resize = Some(resize);
    pointer(&mut owner, &mut window, press([8, 11], false));
    assert_eq!(generation(&owner, document), before_gen);
    assert_eq!(point_position(&owner, document, point.id), [0.; 3]);
    assert_eq!(
        window.rays.get() - rays_before_release,
        expected_release_rays
    );
    assert!(!window.preview);
    assert!(!window.resize_pending.get());

    window.resize = None;
    pointer(&mut owner, &mut window, press([8, 11], false));
    assert_eq!(generation(&owner, document), before_gen);
}

fn create_point(owner: &mut TestOwner, document: u64) -> SpatialSketchPoint {
    owner
        .spatial_sketch_from_gui(GuiSpatialSketchAction::Start)
        .unwrap();
    owner.add_spatial_free_point_for_test(document, [0., 0., 0.], false);
    let sketch = active_sketch(owner, document);
    sketch.points()[0]
}

fn active_sketch(
    owner: &TestOwner,
    document: u64,
) -> oblikovati_model::spatial_sketch::SpatialSketch {
    let session = owner.documents().workspace().session(document).unwrap();
    session.snapshot().sketches.spatial_sketches()[0].clone()
}

fn point_position(
    owner: &TestOwner,
    document: u64,
    point: oblikovati_model::sketch::SketchEntityId,
) -> [f64; 3] {
    active_sketch(owner, document)
        .point(point)
        .unwrap()
        .position
}

fn generation(owner: &TestOwner, document: u64) -> u64 {
    owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation()
}

fn pointer(owner: &mut TestOwner, window: &mut ResizingWindow, event: ViewportEvent) {
    owner.process_live_window_inputs(&[event], window).unwrap();
}

fn motion(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })
}

fn press(position: [i32; 2], pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: Default::default(),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Resize {
    Clear,
    Ray,
    PendingRay,
}

struct ResizingWindow {
    point: SpatialSketchPoint,
    resize: Option<Resize>,
    surface: Cell<u64>,
    resize_pending: Cell<bool>,
    preview: bool,
    rays: Cell<usize>,
}

impl ResizingWindow {
    fn new(point: SpatialSketchPoint) -> Self {
        Self {
            point,
            resize: None,
            surface: Cell::new(1),
            resize_pending: Cell::new(false),
            preview: false,
            rays: Cell::new(0),
        }
    }
}

impl HeadWindow for ResizingWindow {
    fn synchronize_projection_extent(&mut self) -> Result<bool, String> {
        let changed = self.resize_pending.replace(false);
        if changed {
            self.surface.update(|value| value + 1);
        }
        Ok(changed)
    }

    fn spatial_pointer_scope(&self, _document: u64, _generation: u64) -> Option<[u64; 3]> {
        Some([1, 1, self.surface.get()])
    }

    fn spatial_point_at(
        &self,
        _document: u64,
        _generation: u64,
        _points: &[SpatialSketchPoint],
        _pixel: [i32; 2],
    ) -> Result<Option<SpatialSketchPoint>, String> {
        Ok(Some(self.point))
    }

    fn set_spatial_drag_preview(
        &mut self,
        preview: Option<(u64, u64, &ViewportSpatialPreview)>,
    ) -> Result<bool, String> {
        if preview.is_none() && self.resize == Some(Resize::Clear) {
            self.surface.update(|value| value + 1);
        }
        Ok(std::mem::replace(&mut self.preview, preview.is_some()) != self.preview)
    }

    fn view_camera(&self) -> Result<ViewportCamera, String> {
        Ok(ViewportCamera::default())
    }

    fn view_line(&self, [x, y]: [i32; 2]) -> Result<[[f64; 3]; 2], String> {
        self.rays.update(|value| value + 1);
        match self.resize {
            Some(Resize::Ray) => self.surface.update(|value| value + 1),
            Some(Resize::PendingRay) => self.resize_pending.set(true),
            _ => {}
        }
        Ok([[f64::from(x), f64::from(y), 10.], [0., 0., -1.]])
    }

    fn events(&mut self, _: usize) -> Result<Vec<ViewportEvent>, String> {
        Ok(Vec::new())
    }

    fn present(&mut self) -> Result<HeadPresentation, String> {
        Ok(HeadPresentation::Completed)
    }

    fn wait(&mut self, _: Option<Duration>) -> Result<bool, String> {
        Ok(false)
    }

    fn finish(&mut self) -> Result<(), String> {
        Ok(())
    }
}
