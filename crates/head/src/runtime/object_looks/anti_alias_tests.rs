// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn with_samples(samples: i32) -> Smoothing {
    Smoothing {
        is_on: true,
        samples,
    }
}

#[test]
fn a_view_without_faces_uses_only_the_samples_of_the_lines() {
    let mut state = AntiAlias::default();
    assert_eq!(state.samples_for(ViewportFaces::Lit), 0, "off at the start");
    state.faces = with_samples(8);
    state.lines = with_samples(4);
    assert_eq!(state.samples_for(ViewportFaces::Lit), 8);
    assert_eq!(state.samples_for(ViewportFaces::Hidden), 4);
    state.faces.is_on = false;
    assert_eq!(state.samples_for(ViewportFaces::Gray), 4);
}

#[test]
fn the_warning_about_the_graphics_card_comes_one_time() {
    let mut state = AntiAlias {
        limit: Some(8),
        ..AntiAlias::default()
    };
    assert_eq!(state.supported(4), (4, None));
    let (samples, warning) = state.supported(16);
    assert_eq!(samples, 8);
    assert!(warning.is_some_and(|text| text.contains("at most 8") && text.contains("not 16")));
    assert_eq!(state.supported(32), (8, None));
}

#[test]
fn the_panel_gives_back_its_setting_and_refuses_another_text() {
    let mut panel = smoothing_panel([SHADED, "Shaded Anti-Alias"], with_samples(16));
    assert_eq!(smoothing_of(&panel), Ok(with_samples(16)));
    panel.sections[0].controls.pop();
    let refused = smoothing_of(&panel).expect_err("no number of samples");
    assert!(refused.contains("expected one of"), "{refused}");
}
