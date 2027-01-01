// SPDX-License-Identifier: GPL-2.0-only
use super::{
    paint::{GREEN, GREY, RED},
    tests::{DOWN, Model, flat_surface},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const MAP: &str = "Inspect.DeviationMap";

/// A flat surface at the height `z` from `x`[0] to `x`[1], and from 0 to 10 cm along Y.
fn level(x: [f64; 2], z: f64) -> Value {
    let row = |y: f64| [x[0], 0.5 * (x[0] + x[1]), x[1]].map(|x| [x, y, z]);
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

/// A surface that goes 1 cm down from X = 0 to X = 10 cm.
fn slope() -> Value {
    let row = |y: f64| [0.0, 5.0, 10.0].map(|x| [x, y, -x / 10.0]);
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

fn length(field: &str, text: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Expression(text.into()))
}

fn faces(model: &mut Model) -> Vec<String> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let bodies = evaluated.evaluation().ordered_bodies();
    let keys = bodies.map(|body| {
        let keys = body.face_reference_keys(evaluated.scope(), evaluated.document_guid());
        crate::kernel::body_queries::hex_key(&keys.unwrap()[0])
    });
    keys.map(|key| format!("face:{key}")).collect()
}

fn mapped(model: &mut Model, options: &[(String, PanelValue)]) -> super::pick::ShownLocator {
    let faces = faces(model);
    model.doc.add_locator(MAP, &faces, options, DOWN).unwrap();
    model.shown()
}

/// The color of the corner that is nearest to `x` on the line Y = 5 cm.
fn color_at(shown: &super::pick::ShownLocator, x: f64) -> [f32; 4] {
    let corners = shown.paint.triangles.iter().flatten();
    let gap = |at: &[f64; 3]| (at[0] - x).hypot(at[1] - 5.0);
    let nearest = corners.min_by(|a, b| gap(&a.0).total_cmp(&gap(&b.0)));
    nearest.expect("a corner").1
}

#[test]
fn the_color_follows_the_distance() {
    let mut model = Model::with("networkSurface", &level([0.0, 10.0], 0.0));
    model.add("networkSurface", &slope());
    let options = [
        length("acceptableDistance", "0.5 mm"),
        length("rampDistance", "2 mm"),
    ];
    let shown = mapped(&mut model, &options);
    assert_eq!(shown.problem, None);
    assert_eq!(color_at(&shown, 0.2), GREEN);
    assert_eq!(color_at(&shown, 3.0), RED);
    assert_eq!(color_at(&shown, 9.5), GREY, "more than two ramps away");
    let legend = shown.paint.legend.expect("a legend");
    let texts: Vec<_> = legend
        .limits
        .iter()
        .map(|(_, text)| text.as_str())
        .collect();
    assert_eq!(texts, ["2 mm", "-2 mm", "0.5 mm", "-0.5 mm"]);
}

#[test]
fn a_place_beside_the_reference_is_grey_with_a_hatch() {
    let mut model = Model::with("networkSurface", &level([0.0, 10.0], 0.0));
    model.add("networkSurface", &level([0.0, 5.0], -0.01));
    let options = [
        length("acceptableDistance", "0.1 mm"),
        length("rampDistance", "1 mm"),
    ];
    let shown = mapped(&mut model, &options);
    assert_eq!(color_at(&shown, 2.0), GREEN);
    assert_eq!(color_at(&shown, 8.0), GREY);
    let hatches = &shown.paint.hatches;
    assert!(!hatches.is_empty());
    assert!(
        hatches.iter().flatten().all(|at| at[0] > 4.5),
        "only beside it"
    );
}

#[test]
fn the_sign_follows_the_side_of_the_reference() {
    let mut model = Model::with("networkSurface", &level([0.0, 10.0], 0.0));
    model.add("networkSurface", &level([0.0, 10.0], 0.3));
    let shown = mapped(&mut model, &[length("rampDistance", "2 mm")]);
    let [red, _, blue, _] = color_at(&shown, 5.0);
    assert!(
        blue > 0.8 && red < 0.2,
        "the surface is below the reference"
    );
    model.doc.delete_locator(1).unwrap();
    let absolute = ("Absolute Value Ramp".to_owned(), PanelValue::Toggle(true));
    let shown = mapped(&mut model, &[length("rampDistance", "2 mm"), absolute]);
    assert_eq!(color_at(&shown, 5.0), RED);
}

#[test]
fn a_band_has_one_color() {
    let mut model = Model::with("networkSurface", &level([0.0, 10.0], 0.0));
    model.add("networkSurface", &slope());
    let bands = ("Use Bands".to_owned(), PanelValue::Toggle(true));
    let shown = mapped(&mut model, &[length("rampDistance", "7 mm"), bands]);
    // The bands are 2 mm wide, thus 3.2 mm and 4.6 mm are in the band from 3 mm to 5 mm.
    assert_eq!(color_at(&shown, 3.2), color_at(&shown, 4.6));
    assert_ne!(color_at(&shown, 3.2), color_at(&shown, 5.5));
    let count = shown.paint.legend.expect("a legend").limits.len();
    assert_eq!(
        count, 10,
        "the acceptable limits, and the 8 limits of 7 bands"
    );
}

#[test]
fn a_ramp_that_is_not_larger_than_the_acceptable_distance_is_refused() {
    let model = Model::with("networkSurface", &flat_surface());
    let options = [length("rampDistance", "1 mm")];
    let panel = model.doc.locator_panel(MAP, &options, 0).flatten().unwrap();
    assert!(!panel.is_valid() && panel.refused_fields.contains("rampDistance"));
    let panel = model.doc.locator_panel(MAP, &[], 0).flatten().unwrap();
    assert!(panel.is_valid());
    assert_eq!(panel.sliders["acceptableDistance"], [0.01, 10.0]);
}
