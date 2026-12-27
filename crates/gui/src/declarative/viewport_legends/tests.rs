// SPDX-License-Identifier: GPL-2.0-only
//! The text of a legend and its card in a real frame.

use super::*;
use crate::{GuiCommandState, GuiFrameRequest};

fn stress() -> GuiViewportLegend {
    GuiViewportLegend {
        spec: ViewportLegendSpec {
            id: "s".into(),
            title: "Stress".into(),
            unit: "MPa".into(),
            max: 250.,
            show_peak: true,
            peak_value: Some(Box::new(241.25)),
            ..Default::default()
        },
        colors: vec![[1., 0., 0., 1.], [0., 0., 1., 1.]],
    }
}

/// The labels of the widgets and the number of drawn corners.
fn frame(engine: &mut GuiFrameEngine) -> (Vec<String>, usize) {
    let request = GuiFrameRequest {
        extent: [1280, 900],
        status: None,
        events: Vec::new(),
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
        commands: GuiCommandState::default(),
    };
    let output = engine.frame(&request).unwrap();
    let labels = output.accessible_widgets.into_iter().map(|one| one.label);
    let corners = output.draws.batches.iter().map(|one| one.vertices.len());
    (labels.collect(), corners.sum())
}

#[test]
fn a_card_shows_its_title_its_peak_and_its_bar() {
    let mut engine = GuiFrameEngine::new().unwrap();
    for _ in 0..3 {
        frame(&mut engine);
    }
    let (_, empty) = frame(&mut engine);
    engine.set_viewport_legends(vec![stress()]);
    frame(&mut engine);
    let (labels, corners) = frame(&mut engine);
    for text in ["Stress [MPa]", "Max 241.2"] {
        assert!(
            labels.iter().any(|label| label == text),
            "{text}: {labels:?}"
        );
    }
    assert!(corners > empty, "the card has a bar and labels");
    engine.set_viewport_legends(Vec::new());
    assert!(
        !frame(&mut engine)
            .0
            .iter()
            .any(|label| label.starts_with("Stress"))
    );
}

#[test]
fn a_value_has_four_digits_and_no_zeros_at_its_end() {
    let cases = [
        (0., "0"),
        (12.5, "12.5"),
        (241.25, "241.2"),
        (1000., "1000"),
        (-0.25, "-0.25"),
        (2.5e7, "2.500e7"),
        (4e-6, "4.000e-6"),
    ];
    for (value, text) in cases {
        assert_eq!(value_text(value), text);
    }
}
