// SPDX-License-Identifier: GPL-2.0-only
//! Steps of Transform CV: the CVs are picked in the view while the panel is open, a typed line
//! moves them, and the CVs of the result are read (#4405).

use super::known_patch::{KNOWN_PATCH, cvs, keep_cvs, motions, shaped_patch, spline};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::{click_place, look_down_at},
                notes::{recall, remember},
            },
            captured_panel::assert_captured,
            geometry_probe::{Point3, distance, surface_at},
            nav_pick::view_pick::assert_points_picked,
            shared::{click_ui_widget, submit_line},
            tool_picks::begin,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TOOL: &str = "Surface.EditCvs";
/// The numbers of the picked CVs in the net; the last one is the active CV.
const PICKED: &str = "transform-cv-picked";
/// The normal of the patch at each CV before the change.
const NORMALS: &str = "transform-cv-normals";
/// Largest distance in cm between two readings of one place.
const SAME_CM: f64 = 1e-6; // tol:display
/// The panel covers the left part of the view.
const BESIDE_PANEL_CM: f64 = 7.0;
const PROMPT: &str = "- Prompt: Enter SCALES";

/// The mean of the knots of each CV along one direction: where the CV has most of its effect.
fn knot_means(knots: &[f64], degree: i64) -> Vec<f64> {
    let degree = usize::try_from(degree).expect("a degree");
    let inner = &knots[1..knots.len() - 1];
    let means = inner.windows(degree).map(|own| own.iter().sum::<f64>());
    means.map(|sum| sum / degree as f64).collect()
}

/// An arch along X, thus the normals of two columns of CVs are different.
fn arched_patch(world: &mut BddWorld) {
    shaped_patch(world, 4, |x, y| {
        let height = if (1..3).contains(&x) { 1.0 } else { 0.0 };
        [2.0 * f64::from(x), 2.0 * f64::from(y), height]
    });
    keep_cvs(world);
    let surface = spline(world);
    let along =
        |knots: &Option<Vec<f64>>, degree| knot_means(knots.as_deref().expect("knots"), degree);
    let [us, vs] = [
        along(&surface.knots_u, surface.degree_u),
        along(&surface.knots_v, surface.degree_v),
    ];
    let pairs = us.iter().flat_map(|u| vs.iter().map(move |v| [*u, *v]));
    let normals: Vec<f64> = pairs
        .flat_map(|uv| surface_at(world, KNOWN_PATCH, uv).1)
        .collect();
    remember(world, NORMALS, &normals);
}

fn normals(world: &BddWorld) -> Vec<Point3> {
    recall(world, NORMALS).as_chunks::<3>().0.to_vec()
}

fn open_beside(world: &mut BddWorld, middle: Point3) {
    begin(world, TOOL);
    look_down_at(world, [middle[0] - BESIDE_PANEL_CM, middle[1], middle[2]]);
}

fn keep_picked(world: &mut BddWorld, picked: &[usize]) {
    let places = cvs(world).0;
    let expected: Vec<Point3> = picked.iter().map(|at| places[*at]).collect();
    assert_points_picked(world, &expected, &[]);
    let numbers: Vec<f64> = picked.iter().map(|at| *at as f64).collect();
    remember(world, PICKED, &numbers);
}

fn middle_of(a: Point3, b: Point3) -> Point3 {
    std::array::from_fn(|axis| (a[axis] + b[axis]) / 2.0)
}

/// One click on a hull line picks all CVs of the line.
#[given("a CV row of a patch is picked")]
fn given_picked_row(world: &mut BddWorld) {
    arched_patch(world);
    let (places, width) = cvs(world);
    let at = middle_of(places[width + 1], places[width + 2]);
    open_beside(world, at);
    click_ui_widget(world, "Edge Loop");
    click_place(world, at);
    let row: Vec<usize> = (width..2 * width).collect();
    keep_picked(world, &row);
}

#[given("three picked CVs with one active")]
fn given_three_picked_cvs(world: &mut BddWorld) {
    arched_patch(world);
    let (places, width) = cvs(world);
    let last = width - 1;
    let picked = [width, width + last, last * width + 1];
    open_beside(world, places[picked[2]]);
    for at in picked {
        click_place(world, places[at]);
    }
    keep_picked(world, &picked);
}

fn type_along_normal(world: &mut BddWorld, mode: &str, step_mm: f64) {
    click_ui_widget(world, mode);
    submit_line(world, &format!("{step_mm} 0 0"));
    let count = recall(world, PICKED).len();
    expect::status(world, &[&format!("Transform CV: {count} moved")]);
}

#[when(regex = r"^I move the row along the surface normal by (\d+(?:\.\d+)?) mm$")]
fn when_move_row(world: &mut BddWorld, step_mm: f64) {
    type_along_normal(world, "NUV", step_mm);
}

#[when(regex = r"^I move (\d+(?:\.\d+)?) along N in Parallel mode$")]
fn when_move_parallel(world: &mut BddWorld, step_mm: f64) {
    type_along_normal(world, "Parallel", step_mm);
}

/// Each picked CV went `step_mm` along the normal that `normal_of` gives, and no other CV moved.
fn assert_steps(world: &BddWorld, step_mm: f64, normal_of: impl Fn(usize) -> Point3) {
    let picked = recall(world, PICKED);
    for (at, motion) in motions(world).into_iter().enumerate() {
        let is_picked = picked.contains(&(at as f64));
        let length = if is_picked { step_mm / 10.0 } else { 0.0 };
        let expected = normal_of(at).map(|part| part * length);
        assert!(
            distance(motion.by, expected) < SAME_CM,
            "CV {at}: expected {expected:?} cm, got {motion:?}"
        );
    }
}

#[then(regex = r"^each CV moves (\d+(?:\.\d+)?) mm along its local normal direction$")]
fn then_each_along_own_normal(world: &mut BddWorld, step_mm: f64) {
    let normals = normals(world);
    assert_steps(world, step_mm, |at| normals[at]);
}

#[then(regex = r"^all three move (\d+(?:\.\d+)?) mm along the active CV's normal$")]
fn then_all_along_active_normal(world: &mut BddWorld, step_mm: f64) {
    let normals = normals(world);
    let active = *recall(world, PICKED).last().expect("an active CV") as usize;
    let first = recall(world, PICKED)[0] as usize;
    assert!(
        distance(normals[active], normals[first]) > 0.1,
        "the test needs two different normals, got {normals:?}"
    );
    assert_steps(world, step_mm, |_| normals[active]);
}

/// The captured panel has the prompt of Scale, and the prompt depends on the transform
/// (FUNCTIONAL.md P3-2). Thus the prompt is read after the user chooses Scale; `false` for the text
/// of another panel.
pub(crate) fn assert_transform_panel(world: &mut BddWorld, text: &str) -> bool {
    let (prompt, controls): (Vec<&str>, Vec<&str>) = text
        .lines()
        .partition(|line| line.trim().starts_with(PROMPT));
    if prompt.is_empty() || !text.contains("Transform: Move (default)") {
        return false;
    }
    assert_captured(world, &controls.join("\n"));
    click_ui_widget(world, "Scale");
    assert_captured(world, prompt[0]);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knot_means_of_a_bezier_are_even() {
        let knots = [0.0, 0.0, 0.0, 0.0, 3.0, 3.0, 3.0, 3.0];
        assert_eq!(knot_means(&knots, 3), [0.0, 1.0, 2.0, 3.0]);
    }
}
