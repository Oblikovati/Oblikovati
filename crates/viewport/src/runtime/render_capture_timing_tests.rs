// SPDX-License-Identifier: GPL-2.0-only
//! Split native sketch redraw and readback timings for the frame-budget investigation (#4031).
use super::*;
use crate::{
    ViewportLineStyle, ViewportPlaneFrame, ViewportSketchOverlay, ViewportSketchOverlaySource,
    ViewportSketchPalette, ViewportSketchPrimitive, ViewportSketchRenderItem,
};
use std::time::{Duration, Instant};

struct BenchOverlaySource;

impl ViewportSketchOverlaySource for BenchOverlaySource {
    fn revision(&self) -> u64 {
        1
    }

    fn sample_display(
        &self,
        _deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> Result<ViewportSketchOverlay, String> {
        let items = (0..200_u64)
            .map(|index| {
                let x = index as f64 * 0.04 - 4.;
                ViewportSketchRenderItem {
                    entity_key: Some((1, index + 1001)),
                    is_text: false,
                    primitive: ViewportSketchPrimitive::Paths2D {
                        plane: ViewportPlaneFrame::xy(),
                        paths: vec![vec![[x, -2.], [x, 2.]]],
                        color: palette.geometry().clone(),
                        line_style: ViewportLineStyle::Solid,
                        width: 1.0,
                        transient: false,
                    },
                }
            })
            .collect();
        Ok(ViewportSketchOverlay {
            items,
            declines: Vec::new(),
        })
    }

    fn sample_hover(
        &self,
        _deflection: f64,
        _palette: &ViewportSketchPalette,
    ) -> Result<Vec<ViewportSketchPrimitive>, String> {
        Ok(Vec::new())
    }
}

#[test]
#[ignore = "measure native sketch redraw and capture on the selected GPU"]
fn measure_native_sketch_redraw_and_capture() {
    let runtime = ViewportRuntime::new(ViewportOptions {
        validation: false,
        physical_device: None,
    })
    .unwrap();
    let mut view = runtime
        .open_window("Sketch redraw timing", [1440, 900])
        .unwrap();
    view.poll_events(64).unwrap();
    assert_eq!(view.drawable_extent().unwrap(), [1440, 900]);
    view.set_sketch_overlay_source(Some(Box::new(BenchOverlaySource)))
        .unwrap();
    eprintln!(
        "device={} extent=1440x900 lines=200 warmup=20 samples=120",
        runtime.device_name()
    );
    let samples = measure_frames(&mut view);
    report_samples(&samples);
    view.close();
}

fn measure_frames(view: &mut Viewport) -> Vec<(Duration, Duration)> {
    let mut samples = Vec::with_capacity(120);
    for index in 0..140 {
        let start = Instant::now();
        assert!(view.draw_current_surface().unwrap());
        let draw = start.elapsed();
        let start = Instant::now();
        let ViewportPresentation::Completed(frame) = view.capture_completed_surface().unwrap()
        else {
            panic!("capture: expected a completed frame");
        };
        std::hint::black_box(&frame);
        drop(frame);
        let capture = start.elapsed();
        if index >= 20 {
            samples.push((draw, capture));
        }
    }
    samples
}

fn report_samples(samples: &[(Duration, Duration)]) {
    for (index, (draw, capture)) in samples.iter().enumerate() {
        eprintln!(
            "sample={index} draw_ns={} capture_ns={}",
            draw.as_nanos(),
            capture.as_nanos()
        );
    }
    for (name, mut values) in [
        (
            "draw",
            samples.iter().map(|sample| sample.0).collect::<Vec<_>>(),
        ),
        (
            "capture",
            samples.iter().map(|sample| sample.1).collect::<Vec<_>>(),
        ),
    ] {
        values.sort_unstable();
        eprintln!(
            "{name} p50_ms={:.3} p95_ms={:.3} max_ms={:.3}",
            values[60].as_secs_f64() * 1000.,
            values[113].as_secs_f64() * 1000.,
            values[119].as_secs_f64() * 1000.
        );
    }
}
