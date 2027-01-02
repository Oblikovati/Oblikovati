// SPDX-License-Identifier: GPL-2.0-only
//! The desktop owner can wait for a secondary target without losing its input.
use oblikovati_viewport::{
    Viewport, ViewportEvent, ViewportOptions, ViewportRuntime, ViewportScene, ViewportWake,
};
use std::time::{Duration, Instant};

#[test]
fn a_secondary_resize_wakes_the_owner_and_stays_on_its_window() {
    let runtime = ViewportRuntime::new(ViewportOptions::default()).unwrap();
    let mut main = runtime
        .open_window("Main event target", [640, 480])
        .unwrap();
    let mut drawing = runtime
        .open_document_window("Drawing event target", [180, 140])
        .unwrap();
    let wake = ViewportWake::new().unwrap();
    drain(&mut main);
    drain(&mut drawing);

    let extent = [210, 154];
    drawing.resize(extent).unwrap();
    expect_secondary_resize(&mut main, &mut drawing, &wake, extent);
    wake.wake().unwrap();
    let ready = main
        .wait_events_for_windows(&[&drawing], &wake, Some(Duration::from_secs(1)))
        .unwrap();
    assert!(ready.worker_wake, "{ready:?}");

    drawing.close();
    assert!(
        main.wait_events_for_windows(&[&drawing], &wake, Some(Duration::ZERO))
            .unwrap_err()
            .contains("expected a live view")
    );
}

fn expect_secondary_resize(
    main: &mut Viewport,
    drawing: &mut Viewport,
    wake: &ViewportWake,
    extent: [u32; 2],
) {
    // Openbox can deliver startup configure events before acknowledging the requested extent.
    let deadline = Instant::now() + Duration::from_secs(2);
    let expected = ViewportEvent::Resized(extent);
    loop {
        let timeout = deadline.saturating_duration_since(Instant::now());
        let ready = main
            .wait_events_for_windows(&[drawing], wake, Some(timeout))
            .unwrap();
        if ready.native_events {
            assert!(!main.poll_events(32).unwrap().contains(&expected));
            if drawing.poll_events(32).unwrap().contains(&expected) {
                return;
            }
        }
        assert!(
            Instant::now() < deadline,
            "missing secondary resize {extent:?}"
        );
    }
}

#[test]
fn event_group_requires_live_native_targets_from_the_same_runtime() {
    let runtime = ViewportRuntime::new(ViewportOptions::default()).unwrap();
    let main = runtime
        .open_window("Main event target", [160, 120])
        .unwrap();
    let wake = ViewportWake::new().unwrap();
    let offscreen = runtime.open_offscreen([32, 32]).unwrap();
    assert!(
        main.wait_events_for_windows(&[&offscreen], &wake, Some(Duration::ZERO))
            .unwrap_err()
            .contains("expected a native event source")
    );
    let other_runtime = ViewportRuntime::new(ViewportOptions::default()).unwrap();
    let foreign = other_runtime
        .open_window("Foreign event target", [180, 140])
        .unwrap();
    assert!(
        main.wait_events_for_windows(&[&foreign], &wake, Some(Duration::ZERO))
            .unwrap_err()
            .contains("expected the runtime")
    );
}

#[test]
fn a_closed_window_leaves_the_screen_while_the_renderer_continues() {
    let runtime = ViewportRuntime::new(ViewportOptions::default()).unwrap();
    let main = runtime
        .open_window("Main close target", [640, 480])
        .unwrap();
    let title = format!("Drawing close target {}", std::process::id());
    let mut drawing = runtime.open_document_window(&title, [320, 240]).unwrap();
    drawing
        .submit(&ViewportScene {
            background: [0.; 3],
            dotted_faces: Default::default(),
            edge_colors: Default::default(),
            triangles: Vec::new(),
        })
        .unwrap();
    drawing.present_without_capture().unwrap();
    assert!(visible_window(&title));
    drop(drawing);
    assert!(!visible_window(&title));
    assert!(main.is_presentable());
}

/// True when the X server shows a window with this title.
fn visible_window(title: &str) -> bool {
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, MapState};
    let (connection, screen) = x11rb::connect(None).unwrap();
    let mut waiting = vec![x11rb::connection::Connection::setup(&connection).roots[screen].root];
    while let Some(window) = waiting.pop() {
        let name = connection.get_property(false, window, AtomEnum::WM_NAME, AtomEnum::ANY, 0, 64);
        let name = name.unwrap().reply();
        let attributes = connection.get_window_attributes(window).unwrap().reply();
        // Another client can remove its window between two requests.
        let (Ok(name), Ok(attributes)) = (name, attributes) else {
            continue;
        };
        if name.value == title.as_bytes() && attributes.map_state == MapState::VIEWABLE {
            return true;
        }
        let tree = connection.query_tree(window).unwrap().reply();
        waiting.extend(tree.map(|tree| tree.children).unwrap_or_default());
    }
    false
}

fn drain(window: &mut Viewport) {
    for _ in 0..4 {
        if window.poll_events(32).unwrap().is_empty() {
            return;
        }
    }
    panic!("expected a quiet test window");
}
