// SPDX-License-Identifier: GPL-2.0-only
use super::{
    paint::{GREEN, GREY, RED},
    pick::ShownLocator,
    tests::{DOWN, Model},
};
use crate::kernel::body_queries::hex_key;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const CONTACT: &str = "Inspect.ContactAnalysis";

fn analysed(model: &mut Model, sphere: &str, smallest: &str) -> ShownLocator {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let key = body.body_reference_key(evaluated.scope(), evaluated.document_guid());
    let body = [format!("body:{}", hex_key(key.unwrap()))];
    let field = |id: &str, text: &str| (id.to_owned(), PanelValue::Expression(text.into()));
    let options = [
        field("sphereRadius", sphere),
        field("smallestRadius", smallest),
        // The results do not depend on it, and a small angle needs much time.
        field("triangleAngle", "5 deg"),
    ];
    model
        .doc
        .add_locator(CONTACT, &body, &options, DOWN)
        .unwrap();
    model.shown()
}

/// A trough along Y with the lowest place at X = 5 cm, where it has the radius `radius` in cm.
fn trough(radius: f64) -> Value {
    // The middle point is the corner of a quadratic curve, whose curvature is depth / half^2 there.
    let (half, depth) = (1.0, 1.0 / radius);
    let row = |y: f64| [[5.0 - half, y, 0.0], [5.0, y, -depth], [5.0 + half, y, 0.0]];
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

fn color_at(shown: &ShownLocator, x: f64) -> [f32; 4] {
    let corners = shown.paint.triangles.iter().flatten();
    let gap = |at: &[f64; 3]| (at[0] - x).hypot(at[1] - 5.0);
    let nearest = corners.min_by(|a, b| gap(&a.0).total_cmp(&gap(&b.0)));
    nearest.expect("a corner").1
}

#[test]
fn a_hollow_that_is_smaller_than_the_radius_is_red() {
    let mut model = Model::with("networkSurface", &trough(0.2));
    let shown = analysed(&mut model, "82.5 mm", "3.2 mm");
    assert_eq!(shown.problem, None);
    assert_eq!(color_at(&shown, 5.0), RED);
    assert_eq!(
        color_at(&shown, 4.3),
        GREY,
        "the sphere is wider than the trough"
    );
}

#[test]
fn a_wide_hollow_is_correct_and_a_large_sphere_cannot_touch_it() {
    let mut model = Model::with("networkSurface", &trough(20.0));
    let shown = analysed(&mut model, "82.5 mm", "3.2 mm");
    assert_eq!(color_at(&shown, 5.0), GREEN);
    model.doc.delete_locator(1).unwrap();
    let shown = analysed(&mut model, "500 mm", "3.2 mm");
    assert_eq!(color_at(&shown, 5.0), GREY);
}

/// The fold of two flat surfaces is sharp, and the rest of them is correct.
#[test]
fn a_strip_beside_a_sharp_edge_is_red() {
    let mut model = Model::with(
        "surfacePrimitive",
        &json!({
            "shape": "cylinder", "radius": "50 mm", "height": "40 mm", "capped": true
        }),
    );
    let shown = analysed(&mut model, "82.5 mm", "3.2 mm");
    assert_eq!(shown.problem, None, "{shown:?}");
    let on_top = |color| {
        let corners = shown.paint.triangles.iter().flatten();
        let of_color = corners.filter(move |(_, own)| *own == color);
        of_color.map(|(at, _)| at[0].hypot(at[1]))
    };
    let nearest_red = on_top(RED).fold(f64::INFINITY, f64::min);
    assert!((4.6..=4.7).contains(&nearest_red), "{nearest_red}");
    assert!(on_top(GREEN).any(|from_axis| from_axis < 1.0));
}

#[test]
fn each_field_has_a_slider_in_the_unit_of_the_document() {
    let model = Model::with("networkSurface", &trough(1.0));
    let panel = model.doc.locator_panel(CONTACT, &[], 0).flatten().unwrap();
    assert_eq!(panel.sliders["sphereRadius"], [10.0, 500.0]);
    assert_eq!(panel.sliders["triangleAngle"], [0.05, 5.0]);
    assert_eq!(panel.sliders.len(), 3);
}
