// SPDX-License-Identifier: GPL-2.0-only
//! One isolated native device distinguishes submission from a completed GPU frame.
use super::*;
use crate::{ViewportOptions, ViewportRuntime};
use std::time::Instant;

#[test]
fn native_spatial_preview_has_an_isolated_device_fence() {
    let runtime = ViewportRuntime::new(ViewportOptions::default()).unwrap();
    let mut view = runtime
        .open_window("Spatial preview fence", [480, 360])
        .unwrap();
    let _ = view.poll_events(32).unwrap();
    assert!(view.present_without_capture().unwrap());
    runtime.state.driver.finish_frames().unwrap();
    let before = view.completed_generations().unwrap();
    let blank = view.capture().unwrap();
    let started = Instant::now();
    assert!(
        view.set_spatial_preview(Some(&ViewportSpatialPreview {
            points: vec![[4., 2., 5.]],
            segments: vec![[[-3., -5., 7.], [4., 2., 5.]]],
        }))
        .unwrap()
    );
    assert!(view.present_without_capture().unwrap());
    let submitted = started.elapsed();
    runtime.state.driver.finish_frames().unwrap();
    let finished = started.elapsed();
    let current = view.completed_generations().unwrap();
    assert_eq!(current[..3], before[..3]);
    assert!(current[3] > before[3]);
    assert!(finished >= submitted);
    let shown = view.capture().unwrap();
    assert_ne!(shown.rgba, blank.rgba);
    assert!(view.set_spatial_preview(None).unwrap());
    assert!(view.present_without_capture().unwrap());
    runtime.state.driver.finish_frames().unwrap();
    assert_eq!(view.capture().unwrap().rgba, blank.rgba);
    assert!(runtime.validation_errors().unwrap().is_empty());
    eprintln!(
        "spatial-preview isolated-device-fence software-smoke device={:?} extent=[480, 360] set-to-submit={submitted:?} set-to-fence={finished:?}",
        runtime.device_name()
    );
}
