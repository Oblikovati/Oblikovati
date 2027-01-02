// SPDX-License-Identifier: GPL-2.0-only
//! Skin: a surface through two or more section curves, from its live panel (#4405).

use crate::{
    KEYSYM_CONTROL_L,
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::drawn_panels::{look_down_at, pixel_of},
            edit_panel,
            geometry_probe::{
                Point3, SAME_POINT_CM, body_edges, distance, edge_degree, edge_samples,
                feature_body, nearest_on_surface, surface_at,
            },
            nav_pick::view_pick::assert_drawn_picked,
            shared::{click_ui_widget, create_cv_curve, ensure_part_doc},
            tool_picks::{accept, begin, made, new_features, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_bdd_core::HeldDrag;

const SKIN: &str = "Surface.Skin";
const SECTIONS: &str = "U Curves";
const CROWN: &str = "Crown Mode";
const CROWNED: &str = "Proportional";
/// The place on each section that a click selects, as in the fixture: Y and the height of the
/// inner control points, in cm.
const PLACES: [[f64; 2]; 3] = [[0.0, 2.0], [5.0, 3.0], [10.0, 1.5]];
/// The panel covers the left part of the view.
const BESIDE_PANEL_CM: f64 = 7.0;

fn middle_of([y, height]: [f64; 2]) -> Point3 {
    [5.0, y, 0.75 * height]
}

fn make_sections(world: &mut BddWorld, count: usize) {
    ensure_part_doc(world);
    for (name, [y, height]) in ["SecA", "SecB", "SecC"].iter().zip(PLACES).take(count) {
        let points = [
            [0.0, y, 0.0],
            [3.333, y, height],
            [6.667, y, height],
            [10.0, y, 0.0],
        ];
        create_cv_curve(world, name, &points);
    }
}

/// One section curve of the model.
struct Section {
    feature: String,
    /// The number of its edge in the body of the feature.
    edge: usize,
    /// The name that a selection field shows for it.
    shown: String,
}

/// The section curves in the order A, B, C. In the fixture they are edges of one body.
fn sections(world: &BddWorld) -> Vec<Section> {
    let mut found = Vec::new();
    for body in live_bodies(world) {
        if body
            .face_keys
            .as_ref()
            .is_some_and(|faces| !faces.is_empty())
        {
            continue;
        }
        let feature = body.feature_name.clone();
        let edges = body_edges(world, body, 3);
        let is_alone = edges.len() == 1;
        found.extend(edges.iter().enumerate().map(|(edge, places)| {
            let shown = match is_alone {
                true => feature.clone(),
                false => format!("{feature}: Edge {}", edge + 1),
            };
            let feature = feature.clone();
            (
                places[1][1],
                Section {
                    feature,
                    edge,
                    shown,
                },
            )
        }));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, section)| section).collect()
}

fn section_places(world: &BddWorld, section: &Section) -> Vec<Point3> {
    edge_samples(world, &section.feature, section.edge, 11)
}

/// Add section `index` to the open panel with the additive modifier.
fn add_section(world: &mut BddWorld, index: usize) {
    let at = middle_of(PLACES[index]);
    look_down_at(world, [at[0] - BESIDE_PANEL_CM, at[1], at[2]]);
    let place = pixel_of(world, at);
    let held = HeldDrag {
        button: 1,
        keys: &[KEYSYM_CONTROL_L],
    };
    // A drag without a distance is a click.
    let clicked = world.drag_with(held, place, place);
    clicked.unwrap_or_else(|e| panic!("Ctrl+click section {index} at {place:?}: {e}"));
}

fn pick_section(world: &mut BddWorld, index: usize) {
    pick_edge_near(world, SECTIONS, middle_of(PLACES[index]));
}

fn assert_picks(world: &BddWorld, indices: &[usize]) {
    let sections = sections(world);
    let wanted: Vec<_> = indices
        .iter()
        .map(|&at| sections[at].shown.as_str())
        .collect();
    expect::field_value(world, &format!("Picks of {SECTIONS}"), &wanted.join(", "));
}

fn skin_three(world: &mut BddWorld) {
    begin(world, SKIN);
    pick_section(world, 0);
    add_section(world, 1);
    add_section(world, 2);
    assert_picks(world, &[0, 1, 2]);
    accept(world);
}

fn assert_goes_through(world: &BddWorld, skin: &str, count: usize) {
    for section in sections(world).iter().take(count) {
        let (gap, _) = nearest_on_surface(world, skin, &section_places(world, section));
        assert!(
            gap < SAME_POINT_CM,
            "{skin:?} is {gap} cm from {:?}",
            section.shown
        );
    }
}

#[given("Skin is active")]
fn given_skin_active(world: &mut BddWorld) {
    if live_bodies(world).is_empty() {
        make_sections(world, 3);
    }
    begin(world, SKIN);
}

#[when("I select section curve A and then section curve B")]
fn when_select_curve_a_then_b(world: &mut BddWorld) {
    pick_section(world, 0);
    pick_section(world, 1);
    assert_picks(world, &[0, 1]);
    click_ui_widget(world, "Apply");
}

/// Each line between equal parameters of A and B is on a ruled surface.
#[then("a ruled surface is created between A and B")]
fn then_ruled_surface_created(world: &mut BddWorld) {
    let skin = made(world);
    let sections = sections(world);
    let [a, b] = [0, 1].map(|at| section_places(world, &sections[at]));
    let middle = |(a, b): (&Point3, &Point3)| std::array::from_fn(|i| (a[i] + b[i]) / 2.0);
    let middles: Vec<Point3> = a.iter().zip(&b).map(middle).collect();
    let (gap, _) = nearest_on_surface(world, &skin, &middles);
    assert!(gap < SAME_POINT_CM, "{skin:?} is {gap} cm from the rules");
    assert_goes_through(world, &skin, 2);
}

/// The tool is still open. The third plain click makes the skin between C and B, and A is the
/// first section of the one after it.
#[then("a third plain selection starts a new skin rather than extending the first")]
fn then_third_plain_selection_starts_new_skin(world: &mut BddWorld) {
    for index in [2, 1, 0] {
        pick_section(world, index);
    }
    assert_picks(world, &[0]);
    let skins = new_features(world);
    assert_eq!(skins.len(), 2, "skins: {skins:?}");
}

#[when("I select curve A, then add curves B and C with the additive selection modifier")]
fn when_select_a_add_b_c(world: &mut BddWorld) {
    pick_section(world, 0);
    add_section(world, 1);
    add_section(world, 2);
}

#[then("one surface passes through A, B and C in selection order")]
fn then_one_surface_passes_through_abc(world: &mut BddWorld) {
    assert_picks(world, &[0, 1, 2]);
    accept(world);
    let skin = made(world);
    assert_goes_through(world, &skin, 3);
}

#[given("a three-section skin through A, B and C is being edited")]
fn given_three_section_skin_editing(world: &mut BddWorld) {
    make_sections(world, 3);
    skin_three(world);
    let skin = made(world);
    edit_panel::open(world, &skin);
}

#[when("I set Topology to Closed")]
fn when_set_topology_closed(world: &mut BddWorld) {
    reveal(world, "Topology");
    edit_panel::set_open_choice(world, "Topology", "Closed");
    edit_panel::close_with(world, "OK");
}

/// The start and the end of the surface are the same curve, and the surface has one normal there.
#[then("the surface connects section C back to section A as a periodic surface")]
fn then_surface_connects_c_back_to_a(world: &mut BddWorld) {
    let skin = made(world);
    assert_goes_through(world, &skin, 3);
    for u in [0.2, 0.5, 0.8] {
        let [start, end] = [0.0, 1.0].map(|v| surface_at(world, &skin, [u, v]));
        let gap = distance(start.0, end.0);
        assert!(gap < SAME_POINT_CM, "u = {u}: {gap} cm open");
        let turn = distance(start.1, end.1);
        assert!(
            turn < 1e-3,
            "u = {u}: normals {:?} and {:?}",
            start.1,
            end.1
        );
    }
}

fn commit_two_section_skin(world: &mut BddWorld, set_options: impl FnOnce(&mut BddWorld)) {
    make_sections(world, 3);
    begin(world, SKIN);
    pick_section(world, 0);
    pick_section(world, 1);
    set_options(world);
    accept(world);
}

/// Make a skin through the curves A and B, with a crown that is not the usual choice.
///
/// # Example
/// `let skin = add_crowned_skin(world);`
pub(crate) fn add_crowned_skin(world: &mut BddWorld) -> String {
    commit_two_section_skin(world, |world| {
        edit_panel::set_open_choice(world, CROWN, CROWNED);
    });
    made(world)
}

/// The panel of the skin from [`add_crowned_skin`] is open with its crown, and the view shows that
/// A and B are its curves and that C is not.
///
/// # Example
/// `assert_crowned_skin_open(world);`
pub(crate) fn assert_crowned_skin_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Network Surface"], true);
    assert_picks(world, &[0, 1]);
    reveal(world, CROWN);
    expect::field_value(world, CROWN, CROWNED);
    for (index, place) in PLACES.into_iter().enumerate() {
        assert_drawn_picked(world, middle_of(place), index < 2);
    }
}

#[given("a two-section skin committed in the Model Browser")]
fn given_two_section_skin_with_history(world: &mut BddWorld) {
    commit_two_section_skin(world, |_| ());
}

#[when(
    "I invoke Edit Feature on it in the Model Browser and add curve C with the additive modifier"
)]
fn when_edit_history_add_c(world: &mut BddWorld) {
    let skin = made(world);
    edit_panel::open(world, &skin);
    click_ui_widget(world, SECTIONS);
    add_section(world, 2);
    assert_picks(world, &[0, 1, 2]);
    edit_panel::close_with(world, "OK");
}

#[then("the skin is rebuilt through A, B and C")]
fn then_skin_rebuilt_through_abc(world: &mut BddWorld) {
    let skin = made(world);
    assert_goes_through(world, &skin, 3);
}

#[given("three section curves")]
fn given_three_section_curves(world: &mut BddWorld) {
    make_sections(world, 3);
}

#[when("I skin them")]
fn when_skin_them(world: &mut BddWorld) {
    skin_three(world);
}

/// The sections have the degree 3, thus only the two sides across them have the degree 2.
#[then("the surface V degree is 2")]
fn then_surface_v_degree_is_2(world: &mut BddWorld) {
    let skin = made(world);
    let edges = feature_body(world, &skin).edge_keys.unwrap_or_default();
    let degrees = (0..edges.len()).map(|edge| edge_degree(world, &skin, edge));
    let mut degrees: Vec<_> = degrees.collect();
    degrees.sort_unstable();
    assert_eq!(degrees, [2, 2, 3, 3], "degrees of the sides of {skin:?}");
}

fn set_number(world: &mut BddWorld, field: &str, value: &str) {
    reveal(world, field);
    fill_field(world, field, value);
}

fn turn_on(world: &mut BddWorld, field: &str) {
    reveal(world, field);
    click_ui_widget(world, field);
    expect::widget_checked(world, &[field], true);
}

fn set_proportional_crown(world: &mut BddWorld) {
    reveal(world, "Crown Mode");
    edit_panel::set_open_choice(world, "Crown Mode", "Proportional");
    set_number(world, "Crown Value", "0.5");
}

#[given(
    "a committed two-section skin whose Crown Mode is Proportional with Crown Value 0.5, Crown Shape 2 and Crown Flip on"
)]
fn given_crowned_skin(world: &mut BddWorld) {
    commit_two_section_skin(world, |world| {
        set_proportional_crown(world);
        set_number(world, "Crown Shape", "2");
        turn_on(world, "Crown Flip");
    });
}

#[then(
    "Crown Mode shows Proportional, Crown Value shows 0.5, Crown Shape shows 2 and Crown Flip is on"
)]
fn then_crown_is_kept(world: &mut BddWorld) {
    reveal(world, "Crown Flip");
    expect::field_value(world, "Crown Mode", "Proportional");
    expect::field_value(world, "Crown Value", "0.5");
    expect::field_value(world, "Crown Shape", "2");
    expect::widget_checked(world, &["Crown Flip"], true);
}

#[given("a committed two-section skin whose Crown Mode is Proportional with Crown Value 0.5")]
fn given_proportional_skin(world: &mut BddWorld) {
    commit_two_section_skin(world, set_proportional_crown);
}

#[when(
    "I choose Edit Feature, set Crown Mode to Absolute with Crown Value 3 mm and then set Crown Mode back to Proportional"
)]
fn when_change_crown_mode_twice(world: &mut BddWorld) {
    let skin = made(world);
    edit_panel::open(world, &skin);
    reveal(world, "Crown Mode");
    edit_panel::set_open_choice(world, "Crown Mode", "Absolute");
    set_number(world, "Crown Value", "3 mm");
    expect::field_value(world, "Crown Value", "3 mm");
    edit_panel::set_open_choice(world, "Crown Mode", "Proportional");
}

#[then("Crown Value shows 0.5")]
fn then_crown_value_is_half(world: &mut BddWorld) {
    expect::field_value(world, "Crown Value", "0.5");
}

#[given(
    "a committed two-section skin with Explicit Control on, degree 5 in U, 2 spans in U and Bezier surfaces on"
)]
fn given_structured_skin(world: &mut BddWorld) {
    commit_two_section_skin(world, |world| {
        turn_on(world, "Explicit Control");
        set_number(world, "Degree U", "5");
        set_number(world, "Spans U", "2");
        turn_on(world, "Bezier Surfaces");
    });
}

#[then(
    "Explicit Control is on, the degree in U shows 5, the spans in U show 2 and Bezier surfaces is on"
)]
fn then_structure_is_kept(world: &mut BddWorld) {
    reveal(world, "Bezier Surfaces");
    expect::widget_checked(world, &["Explicit Control", "Bezier Surfaces"], true);
    expect::field_value(world, "Degree U", "5");
    expect::field_value(world, "Spans U", "2");
}
