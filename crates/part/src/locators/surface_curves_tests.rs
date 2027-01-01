// SPDX-License-Identifier: GPL-2.0-only
use super::{
    pick::ShownLocator,
    tests::{DOWN, Model, flat_surface},
};
use crate::{kernel::body_queries::hex_key, vec3::dist};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const CURVATURE: &str = "Inspect.CurvatureEvaluation";
const HORIZON: &str = "Inspect.Horizon";

fn typed(field: &str, text: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Expression(text.into()))
}

fn choice(field: &str, value: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Choice(value.into()))
}

fn sphere() -> Model {
    Model::with(
        "surfacePrimitive",
        &json!({ "shape": "sphere", "radius": "10 mm" }),
    )
}

fn evaluate(
    model: &mut Model,
    command: &str,
    options: &[(String, PanelValue)],
) -> Result<ShownLocator, String> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let keys = body.face_reference_keys(evaluated.scope(), evaluated.document_guid());
    let faces: Vec<_> = keys
        .unwrap()
        .iter()
        .map(|key| format!("face:{}", hex_key(key)))
        .collect();
    let added = model.doc.add_locator(command, &faces, options, DOWN);
    added.map_err(|cause| cause.to_string())?;
    let shown = model.shown();
    match shown.problem {
        Some(cause) => Err(cause),
        None => Ok(shown),
    }
}

fn largest(shown: &ShownLocator, error: impl Fn(&[f64; 3]) -> f64) -> f64 {
    let places = shown.lines.iter().flatten();
    places.map(|at| error(at).abs()).fold(0.0, f64::max)
}

/// The length of all curves. It shows that no part is absent and that no part is there twice.
fn total_length(shown: &ShownLocator) -> f64 {
    let steps = shown.lines.iter().flat_map(|line| line.array_windows());
    steps.map(|[from, to]| dist(*from, *to)).sum()
}

#[test]
fn the_horizon_of_a_sphere_from_above_is_its_equator() {
    let options = [choice("horizonType", "Orthogonal")];
    let shown = evaluate(&mut sphere(), HORIZON, &options).unwrap();
    assert!(largest(&shown, |at| at[2]) < 1e-7);
    assert!((total_length(&shown) - std::f64::consts::TAU).abs() < 0.01);
    assert!(largest(&shown, |at| at[0].hypot(at[1]) - 1.0) < 1e-7);
}

/// The plane of the horizon is at radius^2 / distance from the center, because there the line to the
/// eye is square to the radius.
#[test]
fn an_eye_sees_less_than_half_of_a_sphere() {
    let options = [typed("viewPointX", "40 mm")];
    let shown = evaluate(&mut sphere(), HORIZON, &options).unwrap();
    assert!(!shown.lines.is_empty());
    assert!(largest(&shown, |at| at[0] - 0.25) < 1e-7);
    assert!(
        shown
            .details
            .contains(&"View Point at 40 mm, 0 mm, 0 mm".to_owned())
    );
}

/// From the side, the horizon goes through the two poles, where the sphere has no tangent plane in
/// its parameters.
#[test]
fn a_horizon_goes_to_the_poles() {
    let options = [
        choice("horizonType", "Orthogonal"),
        typed("viewDirectionX", "1"),
        typed("viewDirectionZ", "0"),
    ];
    let shown = evaluate(&mut sphere(), HORIZON, &options).unwrap();
    assert!(largest(&shown, |at| at[0]) < 1e-6);
    assert!((largest(&shown, |at| at[2]) - 1.0).abs() < 1e-6);
    assert!((total_length(&shown) - std::f64::consts::TAU).abs() < 0.01);
}

#[test]
fn an_eye_on_the_surface_and_a_direction_without_a_length_have_no_horizon() {
    let on_sphere = [typed("viewPointX", "10 mm")];
    let shown = evaluate(&mut sphere(), HORIZON, &on_sphere).unwrap();
    assert!(shown.lines.is_empty());
    assert!(
        shown
            .details
            .contains(&"The view point is on the surface".to_owned())
    );
    let none = [
        choice("horizonType", "Orthogonal"),
        typed("viewDirectionZ", "0"),
    ];
    let refused = evaluate(&mut sphere(), HORIZON, &none).unwrap_err();
    assert!(refused.contains("View Direction 0, 0, 0"), "{refused}");
}

/// At the angle a of its tube, a torus has the curvature cos a / (r (R + r cos a)). For 0.004 per mm^2
/// with the radii 20 mm and 5 mm, cos a is 4 / 9, and the distance from the axis is 200 / 9 mm.
#[test]
fn a_curve_has_one_gaussian_curvature() {
    let torus = json!({ "shape": "torus", "majorRadius": "20 mm", "minorRadius": "5 mm" });
    let mut model = Model::with("surfacePrimitive", &torus);
    let options = [typed("curvatureValue", "0.004"), typed("subdivisions", "5")];
    let shown = evaluate(&mut model, CURVATURE, &options).unwrap();
    assert!(largest(&shown, |at| at[0].hypot(at[1]) - 20.0 / 9.0) < 1e-5);
    // One circle is on the upper half, and one on the lower half.
    let circles = 2.0 * std::f64::consts::TAU * 20.0 / 9.0;
    assert!((total_length(&shown) - circles).abs() < 0.1);
    assert_eq!(shown.labels[0].1, "Gaussian: 0.004/mm^2");
    model.reopen();
    assert_eq!(model.shown(), shown);
}

#[test]
fn a_plane_that_is_seen_from_its_side_has_no_horizon() {
    let mut flat = Model::with("networkSurface", &flat_surface());
    let shown = evaluate(&mut flat, HORIZON, &[typed("viewPointX", "-50 mm")]).unwrap();
    assert!(shown.lines.is_empty());
    assert!(
        shown
            .details
            .contains(&"No horizon on this surface".to_owned())
    );
}

#[test]
fn a_surface_without_such_a_curve_tells_it() {
    let mut flat = Model::with("networkSurface", &flat_surface());
    let shown = evaluate(&mut flat, CURVATURE, &[]).unwrap();
    assert!(
        shown
            .details
            .contains(&"Face has constant curvature".to_owned())
    );
    let shown = evaluate(&mut sphere(), CURVATURE, &[typed("curvatureValue", "5")]).unwrap();
    let missing = "No iso-curvature curve for this value".to_owned();
    assert!(shown.details.contains(&missing));
}

#[test]
fn the_panel_has_a_point_for_an_eye_and_a_direction_for_a_parallel_view() {
    let model = sphere();
    let parallel = [choice("horizonType", "Orthogonal")];
    let fields = |options: &[(String, PanelValue)]| {
        let panel = model.doc.locator_panel(HORIZON, options, 0).flatten();
        let controls = panel.unwrap().sections.remove(0).controls;
        controls
            .iter()
            .map(|it| it.id().to_owned())
            .collect::<Vec<_>>()
    };
    let eye = [
        "horizonType",
        "viewPointX",
        "viewPointY",
        "viewPointZ",
        "point",
    ];
    assert_eq!(fields(&[]), eye);
    assert_eq!(
        fields(&parallel)[1..],
        ["viewDirectionX", "viewDirectionY", "viewDirectionZ"]
    );
    assert_eq!(model.doc.locator_view_point(HORIZON, &parallel), None);
}
