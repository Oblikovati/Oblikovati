// SPDX-License-Identifier: GPL-2.0-only
//! The Equation Curve panel of a planar sketch in the live window (#4430): the steps type the
//! equations and click the buttons, and the checks compare the curves of the sketch.

use super::super::{
    shared::{click_ui, invoke_command},
    shared_asserts::{active_sketch_entities, distance},
};
use crate::{
    steps::{drawing::panel_fields::enter_text, expect},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

type Place = [f64; 2];

pub(super) const TOOL: &str = "Equation Curve";
pub(super) const UNITS: &str = "Show units";
pub(super) const TRANSFORM: &str = "Show transform";
/// The contract name of the curve.
const KIND: &str = "equationCurve";
/// The one field of the panel for both equations of a parametric Cartesian curve.
const PAIR: &str = "x(t); y(t)";
/// The scenario state has the equation curves after each step here.
const STATES: &str = "equation_states";
const CHANGE_TIME: Duration = Duration::from_millis(4000);
/// Two curves are equal when their points differ by less than this, in centimeters.
const SAME_CM: f64 = 1.0e-6; // tol:test

/// The form of the equation, the equations, and the range of the parameter.
pub(super) struct Equation {
    pub(super) form: [&'static str; 2],
    pub(super) fields: &'static [(&'static str, &'static str)],
}

pub(super) const PARAMETRIC: Equation = Equation {
    form: ["Parametric", "Cartesian"],
    fields: &[("x(t)", "t"), ("y(t)", "t*t"), ("tmin", "0"), ("tmax", "1")],
};
pub(super) const EXPLICIT: Equation = Equation {
    form: ["Explicit", "Cartesian"],
    fields: &[("y(x)", "x*x / 1")],
};
pub(super) const CIRCLE: Equation = Equation {
    form: ["Explicit", "Polar"],
    fields: &[("r(a)", "5"), ("amin", "0"), ("amax", "360")],
};
pub(super) const QUARTER: Equation = Equation {
    form: ["Parametric", "Polar"],
    fields: &[
        ("r(t)", "1"),
        ("a(t)", "90*t"),
        ("tmin", "0"),
        ("tmax", "1"),
    ],
};
pub(super) const LINKED: Equation = Equation {
    form: ["Parametric", "Polar"],
    fields: &[
        ("r(t)", "d37"),
        ("a(t)", "90*t"),
        ("tmin", "0"),
        ("tmax", "1"),
    ],
};

/// The end points of each equation curve of the sketch, in centimeters.
fn curves(world: &BddWorld) -> Vec<Vec<Place>> {
    let rows = active_sketch_entities(world).into_iter();
    let rows = rows.filter(|row| row.kind == KIND);
    rows.map(|row| super::common::entity_points_cm(&row))
        .collect()
}

fn states(world: &BddWorld) -> Vec<Vec<Vec<Place>>> {
    let text = world.sketch.kv.get(STATES);
    text.map(|text| serde_json::from_str(text).expect("states as JSON"))
        .unwrap_or_default()
}

/// Keep the equation curves as the newest state.
///
/// # Example
/// `equation_tool::note(world)`
pub(super) fn note(world: &mut BddWorld) {
    let mut states = states(world);
    states.push(curves(world));
    let text = serde_json::to_string(&states).expect("states as JSON");
    world.sketch.kv.insert(STATES.into(), text);
}

fn is_same(found: &[Vec<Place>], wanted: &[Vec<Place>]) -> bool {
    let near = |(a, b): (&Place, &Place)| distance(*a, *b) < SAME_CM;
    let same = |(a, b): (&Vec<Place>, &Vec<Place>)| a.len() == b.len() && a.iter().zip(b).all(near);
    found.len() == wanted.len() && found.iter().zip(wanted).all(same)
}

/// The equation curves are as in the state `back` changes before the newest one.
///
/// # Example
/// `equation_tool::is_at(world, 1)` after one Undo.
pub(super) fn is_at(world: &BddWorld, back: usize) {
    let states = states(world);
    let index = states.len().checked_sub(back + 1);
    let index = index.unwrap_or_else(|| panic!("states: expected {back} changes, got {states:?}"));
    let wanted = &states[index];
    let settled = wait_for(CHANGE_TIME, || {
        is_same(&curves(world), wanted).then_some(())
    });
    assert!(
        settled.is_some(),
        "equation curves: expected {wanted:?}, got {:?} (cm)",
        curves(world)
    );
}

/// One more equation curve is in the sketch, and the earlier ones did not change. The curves become
/// the newest state.
///
/// # Example
/// `equation_tool::is_added(world)`
pub(super) fn is_added(world: &mut BddWorld) {
    let before = states(world).pop().unwrap_or_default();
    let fits = |found: &[Vec<Place>]| {
        found.len() == before.len() + 1 && is_same(&found[..before.len()], &before)
    };
    let settled = wait_for(CHANGE_TIME, || fits(&curves(world)).then_some(()));
    assert!(
        settled.is_some(),
        "equation curves: expected one after {before:?}, got {:?} (cm)",
        curves(world)
    );
    note(world);
}

/// The newest curve has a different shape, and the other ones did not change. The curves become the
/// newest state.
///
/// # Example
/// `equation_tool::last_is_changed(world)`
pub(super) fn last_is_changed(world: &mut BddWorld) {
    let before = states(world).pop().unwrap_or_default();
    let changed = || {
        let found = curves(world);
        (found.len() == before.len() && !is_same(&found, &before)).then_some(())
    };
    let settled = wait_for(CHANGE_TIME, changed);
    assert!(
        settled.is_some(),
        "equation curves: expected a change of {before:?} (cm)"
    );
    note(world);
}

/// The two ends of the newest equation curve, in centimeters.
///
/// # Example
/// `let [start, end] = equation_tool::ends(world);`
pub(super) fn ends(world: &BddWorld) -> [Place; 2] {
    let curves = curves(world);
    match curves.last().map(Vec::as_slice) {
        Some([start, .., end]) => [*start, *end],
        other => panic!("equation curve: expected its two ends, got {other:?}"),
    }
}

/// The two ends of the newest curve in the newest noted state, in centimeters.
///
/// # Example
/// `let [start, _] = equation_tool::noted_ends(world);`
pub(super) fn noted_ends(world: &BddWorld) -> [Place; 2] {
    let state = states(world).pop().unwrap_or_default();
    match state.last().map(Vec::as_slice) {
        Some([start, .., end]) => [*start, *end],
        other => panic!("noted equation curve: expected its two ends, got {other:?}"),
    }
}

/// Start the command, and keep the curves from before. The ribbon does not have this command: its
/// list below Line has only the splines and the bridge curve.
///
/// # Example
/// `equation_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    super::common::ensure_active_sketch(world);
    if states(world).is_empty() {
        note(world);
    }
    invoke_command(world, "Sketch.EquationCurve");
    is_open(world, true);
}

/// The panel is open, or it is closed.
///
/// # Example
/// `equation_tool::is_open(world, false)`
pub(super) fn is_open(world: &BddWorld, open: bool) {
    expect::panel_open(world, &[TOOL], open);
}

/// Choose each of `names` in the panel, such as "Parametric" and "Polar".
///
/// # Example
/// `equation_tool::choose(world, &["Explicit"])`
pub(super) fn choose(world: &mut BddWorld, names: &[&str]) {
    for name in names {
        click_ui(world, name);
    }
    has_form(world, names);
}

/// The panel shows each of `names` as chosen.
///
/// # Example
/// `equation_tool::has_form(world, &["Parametric", "Polar"])`
pub(super) fn has_form(world: &BddWorld, names: &[&str]) {
    expect::widget_checked(world, names, true);
}

/// Start the command, choose the form, and type the equations.
///
/// # Example
/// `equation_tool::fill(world, &equation_tool::QUARTER)`
pub(super) fn fill(world: &mut BddWorld, equation: &Equation) {
    open(world);
    choose(world, &equation.form);
    for (field, value) in equation.fields {
        enter_text(world, field, value);
    }
}

/// Make a curve with the panel, and see it in the sketch.
///
/// # Example
/// `equation_tool::create(world, &equation_tool::EXPLICIT)`
pub(super) fn create(world: &mut BddWorld, equation: &Equation) {
    fill(world, equation);
    accept(world);
    is_added(world);
}

/// Make the straight curve from the origin to (20, 20) mm with the live fields of the panel.
///
/// # Example
/// `equation_tool::create_diagonal(world)`
pub(super) fn create_diagonal(world: &mut BddWorld) {
    open(world);
    enter_text(world, PAIR, "20*t; 20*t");
    enter_text(world, "t min", "0");
    enter_text(world, "t max", "1");
    accept(world);
    is_added(world);
    let ends = ends(world);
    let wanted = [[0.0, 0.0], [2.0, 2.0]];
    assert!(
        ends.iter()
            .zip(wanted)
            .all(|(a, b)| distance(*a, b) < SAME_CM),
        "equation curve: expected the ends {wanted:?}, got {ends:?} (cm)"
    );
}

/// Click OK; the command ends.
///
/// # Example
/// `equation_tool::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    click_ui(world, "OK");
    is_open(world, false);
    expect::status(world, &["Ready"]);
}

/// The buttons that accept the equation are enabled, or they are not.
///
/// # Example
/// `equation_tool::can_accept(world, false)`
pub(super) fn can_accept(world: &BddWorld, enabled: bool) {
    expect::widget_enabled(world, &["OK"], enabled);
}

/// The field `name` has the text `value`, in the color of an error, and OK is disabled.
///
/// # Example
/// `equation_tool::is_refused(world, "y(x)", "x*")`
pub(super) fn is_refused(world: &mut BddWorld, name: &str, value: &str) {
    expect::field_value(world, name, value);
    expect::red_text(world, name);
    can_accept(world, false);
}

/// Open the editor of the curve `name` from its row in the browser.
///
/// # Example
/// `equation_tool::edit(world, "Equation Curve3")`
pub(super) fn edit(world: &mut BddWorld, name: &str) {
    expect::browser_rows(world, &[name], true);
    let clicked = world.right_click_widget(name);
    clicked.unwrap_or_else(|cause| panic!("right-click the row {name:?}: {cause}"));
    expect::text_shown(world, &["Edit Equation Curve"]);
    click_ui(world, "Edit Equation Curve");
    is_open(world, true);
}

#[cfg(test)]
mod tests {
    use super::is_same;

    #[test]
    fn curves_are_equal_only_with_all_points() {
        let one = vec![vec![[0.0, 0.0], [2.0, 2.0]]];
        let moved = vec![vec![[0.0, 0.0], [2.0, 2.1]]];
        assert!(is_same(&one, &one));
        assert!(!is_same(&one, &moved) && !is_same(&one, &[]));
    }
}
