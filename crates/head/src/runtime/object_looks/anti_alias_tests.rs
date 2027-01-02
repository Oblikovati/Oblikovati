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
    let mut looks = ViewLooks::default();
    assert_eq!(
        samples_of(&looks, ViewportFaces::Lit),
        0,
        "off at the start"
    );
    (looks.smooth_faces, looks.face_samples) = (true, 8);
    (looks.smooth_lines, looks.line_samples) = (true, 4);
    assert_eq!(samples_of(&looks, ViewportFaces::Lit), 8);
    assert_eq!(samples_of(&looks, ViewportFaces::Hidden), 4);
    looks.smooth_faces = false;
    assert_eq!(samples_of(&looks, ViewportFaces::Gray), 4);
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
