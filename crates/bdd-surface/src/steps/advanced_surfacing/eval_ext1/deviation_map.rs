// SPDX-License-Identifier: GPL-2.0-only
//! The colored map of the distances from a surface to a scan or to other surfaces (#4405).

use super::eval_diagnostics::{Hue, assert_place_colour, assert_seen_colour, hue};
use crate::steps::{
    advanced_surfacing::{
        audit::{
            collections::{add_flat_patch, add_level_patch},
            deviation_places::set_camera,
            drawn_panels::{look_down_at, pixel_of},
        },
        geometry_probe::{Point3, dot, minus, surface_at},
        shared::{click_ui_widget, list_model_features},
        subd_mesh_ext::meshes::{Triangle, add_mesh, cross},
        tool_picks::assert_value_refused,
        tool_windows::{fill_field, open_tool},
    },
    drawing::frame_probe::pictures_at,
    expect,
    shell::live_controls::eventually,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const DEVIATION: &str = "Deviation Map";
const SCAN: &str = "ScanMesh";
const SCAN_FILE: &str = "fixtures/cad/advanced-surfacing/patch-and-scan-scan.obj";
const MEASURED: &str = "MeasuredSrf";
const CAMERA_CM: f64 = 30.0;

/// Start the map with its two distances in mm.
fn start_deviation_map(world: &mut BddWorld, acceptable: f64, ramp: f64) {
    open_tool(world, DEVIATION);
    fill_field(world, "Acceptable Distance", &acceptable.to_string());
    fill_field(world, "Ramp Distance", &ramp.to_string());
}

#[given(
    regex = r"^Deviation Map is active with Acceptable Distance ([0-9.]+) mm and Ramp Distance ([0-9.]+) mm$"
)]
fn given_deviation_map_active(world: &mut BddWorld, accept_mm: f64, ramp_mm: f64) {
    start_deviation_map(world, accept_mm, ramp_mm);
}

/// Put the scan of the fixture beside its surface, and give both to the tool.
#[when("I select the surface and then the mesh")]
fn when_select_surface_and_mesh(world: &mut BddWorld) {
    let surface = fixture_surface(world);
    let scan = scan_triangles(world);
    add_mesh(world, SCAN, &scan);
    for name in [surface.as_str(), SCAN] {
        click_feature_row(world, name);
    }
}

/// The tab and the first row of the document have the name of the feature of the fixture too, thus
/// the last row with the name is the one of the feature.
fn click_feature_row(world: &mut BddWorld, name: &str) {
    let centre = eventually("the row of a feature", || {
        let nodes = world.query_widgets().map_err(|cause| cause.to_string())?;
        let mut rows = nodes.iter().filter(|node| node.role == "tree item");
        let row = rows.rfind(|node| node.name == name);
        let centre = row.and_then(|node| node.center());
        centre.ok_or_else(|| format!("expected a browser row {name:?}"))
    });
    let clicked = world.click_at(centre);
    clicked.unwrap_or_else(|e| panic!("click browser row {name:?}: {e}"));
    world.settle_input();
}

fn fixture_surface(world: &BddWorld) -> String {
    let features = list_model_features(world).into_iter();
    let names = features.map(|feature| feature.name);
    let mut surfaces = names.filter(|name| name != SCAN);
    surfaces.next().expect("the surface of the fixture")
}

/// The triangles of the scan in cm. The file has them in mm.
fn scan_triangles(world: &BddWorld) -> Vec<Triangle> {
    let path = world
        .pinned_fixture(SCAN_FILE)
        .expect("the scan of the fixture");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
    triangles_of_obj(&text)
}

fn triangles_of_obj(text: &str) -> Vec<Triangle> {
    let rows = |sign: &'static str| {
        let rows = text.lines().filter_map(move |line| line.strip_prefix(sign));
        rows.map(|row| {
            let mut numbers = row.split_whitespace().map(|it| it.parse::<f64>().unwrap());
            std::array::from_fn::<f64, 3, _>(|_| numbers.next().expect("three numbers"))
        })
    };
    let corners: Vec<Point3> = rows("v ").map(|at| at.map(|it| it / 10.0)).collect();
    let triangle = |corner_numbers: [f64; 3]| corner_numbers.map(|it| corners[it as usize - 1]);
    rows("f ").map(triangle).collect()
}

/// The distance in mm from the surface to the scan, as the file of the fixture gives it.
fn known_distance([u, v]: [f64; 2]) -> f64 {
    let from_bump = (u - 0.7).powi(2) + (v - 0.3).powi(2);
    (1.2 * u + 2.2 * (-from_bump / 0.02).exp()).min(3.0)
}

/// Look at the surface from the side without the scan, because the scan covers the other side.
fn assert_surface_colour(world: &mut BddWorld, uv: [f64; 2], expected: Hue) {
    let name = fixture_surface(world);
    let (at, normal) = surface_at(world, &name, uv);
    let eye = std::array::from_fn(|axis| at[axis] - CAMERA_CM * normal[axis]);
    set_camera(world, eye, at, [0.0, 1.0, 0.0]);
    assert_seen_colour(world, at, expected);
}

#[then(regex = r"^regions within ([0-9.]+) mm are shown as acceptable$")]
fn then_regions_acceptable(world: &mut BddWorld, mm: f64) {
    for uv in [[0.2, 0.8], [0.3, 0.9]] {
        assert!(known_distance(uv) < mm, "{uv:?} is not within {mm} mm");
        assert_surface_colour(world, uv, Hue::Green);
    }
}

/// The scan is on the side of the normal, thus the surface is on the negative side of the scan when
/// both have the same outer side.
#[then(regex = r"^regions beyond ([0-9.]+) mm are shown in the saturated end colour$")]
fn then_regions_saturated(world: &mut BddWorld, mm: f64) {
    let [a, b, c] = scan_triangles(world)[0];
    let scan_normal = cross(minus(b, a), minus(c, a));
    for uv in [[0.7, 0.3], [0.74, 0.3]] {
        assert!(known_distance(uv) > mm, "{uv:?} is not beyond {mm} mm");
        let name = fixture_surface(world);
        let (_, normal) = surface_at(world, &name, uv);
        let is_below = dot(scan_normal, normal) > 0.0;
        assert_surface_colour(world, uv, if is_below { Hue::Blue } else { Hue::Red });
    }
}

#[then("a Ramp Distance not greater than Acceptable Distance is refused")]
fn then_ramp_not_greater_refused(world: &mut BddWorld) {
    let acceptable = expect::number_in_field(world, "Acceptable Distance");
    fill_field(world, "Ramp Distance", &acceptable.to_string());
    assert_value_refused(world, &["Ramp Distance"]);
}

#[given(
    "a coloured surface extending beyond the reference set by more than twice the Ramp Distance"
)]
fn given_surface_extending_beyond_ref(world: &mut BddWorld) {
    add_flat_patch(world, MEASURED, [0.0, 10.0], [0.0, 10.0]);
    add_level_patch(world, "ReferenceSrf", [[0.0, 5.0], [0.0, 10.0]], -0.01);
    start_deviation_map(world, 0.1, 1.0);
}

#[when("I build the deviation map")]
fn when_build_deviation_map(world: &mut BddWorld) {
    for name in [MEASURED, "ReferenceSrf"] {
        click_ui_widget(world, name);
    }
    click_ui_widget(world, "OK");
}

/// A hatched area has two greys, and the area with a distance has a colour.
#[then("those samples are drawn grey with hatching and a legend with band limits in mm is shown")]
fn then_hatched_grey_and_legend(world: &mut BddWorld) {
    assert_place_colour(world, [2.0, 5.0], Hue::Green);
    look_down_at(world, [8.0, 5.0, 0.0]);
    let [left, top] = pixel_of(world, [8.0, 5.0, 0.0]);
    let area = pictures_at(world, &[[left - 20, top - 20, 40, 40]], 40).remove(0);
    let is_grey = area.iter().all(|colour| hue(*colour) == Hue::Grey);
    let level = |colour: &[u8; 3]| colour[1];
    let levels = [area.iter().map(level).min(), area.iter().map(level).max()];
    let contrast = levels[1].zip(levels[0]).map_or(0, |(high, low)| high - low);
    assert!(
        is_grey && contrast > 20,
        "expected grey hatching, got {levels:?}"
    );
    expect::text_shown(world, &["0.1 mm", "1 mm"]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scan_in_mm_has_triangles_in_cm() {
        let text = "# scan\nv 0 0 0\nv 10 0 0\nv 0 20 5\nf 1 2 3\n";
        let expected = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 2.0, 0.5]];
        assert_eq!(triangles_of_obj(text), [expected]);
    }

    #[test]
    fn the_known_distance_has_its_limit_at_the_bump() {
        assert_eq!(known_distance([0.7, 0.3]), 3.0);
        assert!((known_distance([0.0, 1.0])).abs() < 1e-9);
    }
}
