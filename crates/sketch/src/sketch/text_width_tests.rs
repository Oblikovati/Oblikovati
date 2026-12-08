// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn width_requires_the_same_scale_for_all_unicode_scalars() {
    let run = SketchTextRun {
        start: 0,
        end: 1,
        width_percent: Some(Box::new(50.)),
        ..Default::default()
    };
    assert_eq!(
        uniform_sketch_text_width("界", std::slice::from_ref(&run)),
        Some(50.)
    );
    assert_eq!(uniform_sketch_text_width("界B", &[run]), None);
    assert_eq!(uniform_sketch_text_width("界", &[]), Some(100.));
    assert_eq!(sketch_text_width_factor(50.), Some(0.5));
    assert_eq!(sketch_text_width_factor(f64::MIN_POSITIVE), None);
}

#[test]
fn color_distinguishes_inherited_explicit_and_mixed_runs() {
    let run = SketchTextRun {
        start: 0,
        end: 1,
        color: Some(Box::new(Color {
            b: 255,
            opacity: 1.,
            source: oblikovati_api::types::OVERRIDE_COLOR_SOURCE,
            ..Default::default()
        })),
        ..Default::default()
    };
    let runs = std::slice::from_ref(&run);
    assert_eq!(uniform_sketch_text_color("界", &[]), Some(None));
    assert_eq!(
        uniform_sketch_text_color("界", runs),
        Some(run.color.as_deref())
    );
    assert_eq!(uniform_sketch_text_color("界B", runs), None);
}
