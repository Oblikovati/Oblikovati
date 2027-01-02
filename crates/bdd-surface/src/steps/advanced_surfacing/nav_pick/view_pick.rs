// SPDX-License-Identifier: GPL-2.0-only
//! What a user does with the pointer to pick objects in the view, and which objects the
//! application then reports and draws as picked (review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                collections::body_box,
                drawn_panels::{area_at, click_panel, click_place, look_down_at, pixel_of},
            },
            geometry_probe::{
                Point3, SAME_POINT_CM, edge_samples, face_key, feature_body, nearest_on_edge,
            },
            shared::{click_ui_widget, start_named_tool},
        },
        drawing::frame_probe::pictures_at,
        shell::live_controls::eventually,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{BodyInfo, SelectArgs};

/// Distance in cm between a box that the user drags and the objects in it.
const MARGIN_CM: f64 = 1.0;
/// The two colours of picked geometry on the dark background: the border of a face, and an item.
const PICKED_COLOURS: [[u8; 3]; 2] = [[94, 234, 212], [45, 212, 191]];

/// Start `tool`, and click the middle of the surface `name`.
///
/// # Example
/// `pick_with(world, "Pick Visible", "FrontSurface");`
pub(crate) fn pick_with(world: &mut BddWorld, tool: &str, name: &str) {
    start_named_tool(world, tool);
    click_panel(world, name);
}

/// Start a selection tool that has options, and close its panel with OK. The panel covers the left
/// part of the view, and the tool goes on without it.
///
/// # Example
/// `start_pick(world, "Pick CV");`
pub(crate) fn start_pick(world: &mut BddWorld, tool: &str) {
    start_named_tool(world, tool);
    click_ui_widget(world, "OK");
}

/// Start `tool`, look down at the place `at` in cm, and click it.
///
/// # Example
/// `pick_place_with(world, "Pick CV", [0.0, 0.0, 0.0]);`
pub(crate) fn pick_place_with(world: &mut BddWorld, tool: &str, at: Point3) {
    start_named_tool(world, tool);
    look_down_at(world, at);
    click_place(world, at);
}

/// Click the middle of the surface `name`, as the camera shows it now.
///
/// # Example
/// `click_shown(world, "FrontSurface");`
pub(crate) fn click_shown(world: &mut BddWorld, name: &str) {
    let [low, high] = body_box(world, name);
    click_place(world, middle(low, high));
}

/// Make the faces of the surfaces `names` the selection, for the start of a scenario.
///
/// # Example
/// `pick_all(world, &["Panel1", "Panel2"]);`
pub(crate) fn pick_all(world: &BddWorld, names: &[&str]) {
    let face = |name: &&str| format!("face:{}", face_key(world, name));
    let args = SelectArgs {
        refs: Some(names.iter().map(face).collect()),
        mode: "replace".into(),
    };
    let client = world.client().expect("wire client");
    let picked = client.model().select(&args);
    picked.unwrap_or_else(|e| panic!("model.select({args:?}): {e}"));
}

/// Drag the pointer with the left button from one place of the model to another.
///
/// # Example
/// `drag_places(world, [-1.0, 11.0, 0.0], [11.0, -1.0, 0.0]);`
pub(crate) fn drag_places(world: &mut BddWorld, from: Point3, to: Point3) {
    let [start, end] = [from, to].map(|at| pixel_of(world, at));
    let dragged = world.drag_between(start, end, 8);
    dragged.unwrap_or_else(|e| panic!("drag from {from:?} to {to:?} cm: {e}"));
    // The application reads the release of the button in a later frame.
    world.settle_input();
}

/// Look down at the objects `names`, and drag a box from left to right around all of them.
///
/// # Example
/// `box_around(world, &["FrontSurface", "BackSurface"]);`
pub(crate) fn box_around(world: &mut BddWorld, names: &[&str]) {
    let [low, high] = common_box(names.iter().map(|name| body_box(world, name)));
    look_down_at(world, middle(low, high));
    let start = [low[0] - MARGIN_CM, high[1] + MARGIN_CM, high[2]];
    let end = [high[0] + MARGIN_CM, low[1] - MARGIN_CM, high[2]];
    drag_places(world, start, end);
}

fn middle(low: Point3, high: Point3) -> Point3 {
    std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0)
}

fn common_box(boxes: impl Iterator<Item = [Point3; 2]>) -> [Point3; 2] {
    let empty = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    boxes.fold(empty, |[low, high], [a, b]| {
        [
            std::array::from_fn(|axis| low[axis].min(a[axis])),
            std::array::from_fn(|axis| high[axis].max(b[axis])),
        ]
    })
}

/// References of the picked items, as the application reports them.
///
/// # Example
/// `let refs = picked_refs(world)?;`
pub(crate) fn picked_refs(world: &BddWorld) -> Result<Vec<String>, String> {
    let reply = world.client()?.model().selection();
    let reply = reply.map_err(|cause| format!("model.selection: {cause}"))?;
    Ok(reply.refs.unwrap_or_default())
}

/// The feature that made the picked item `text`: a body, one of its faces or edges, or its row.
///
/// # Example
/// `let name = owner(&live_bodies(world), "body/0");`
pub(super) fn owner(bodies: &[BodyInfo], text: &str) -> Option<String> {
    let prefixes = ["face:", "edge:", "body:"];
    let key = prefixes.iter().find_map(|start| text.strip_prefix(start));
    let key = key.unwrap_or(text).to_owned();
    let has = |keys: &Option<Vec<String>>| keys.as_ref().is_some_and(|keys| keys.contains(&key));
    let is_owner = |body: &&BodyInfo| {
        let names = [
            format!("body/{}", body.index),
            format!("feature:{}", body.feature_id),
        ];
        names.iter().any(|name| name == text)
            || body.key == key
            || has(&body.face_keys)
            || has(&body.edge_keys)
    };
    let found = bodies.iter().find(is_owner);
    found.map(|body| body.feature_name.clone())
}

/// The picked items belong to each of the features `names` and to no other, and the view draws the
/// border of each one as picked.
///
/// # Example
/// `assert_picked(world, &["FrontSurface"]);`
pub(crate) fn assert_picked(world: &mut BddWorld, names: &[&str]) {
    assert_reported(world, names);
    for name in names {
        let border = edge_samples(world, name, 0, 5)[1];
        assert_drawn_picked(world, border, true);
    }
}

/// As [`assert_picked`], with a view of each feature in turn, because the view is too small for all.
///
/// # Example
/// `assert_picked_in_turn(world, &["Panel1", "Panel2", "Panel3"]);`
pub(crate) fn assert_picked_in_turn(world: &mut BddWorld, names: &[&str]) {
    assert_reported(world, names);
    for name in names {
        let border = edge_samples(world, name, 0, 5)[1];
        look_down_at(world, border);
        assert_drawn_picked(world, border, true);
    }
}

/// The picked items belong to each of the features `names` and to no other.
///
/// # Example
/// `assert_reported(world, &["FrontSurface", "BackSurface"]);`
pub(crate) fn assert_reported(world: &BddWorld, names: &[&str]) {
    let mut wanted = names.to_vec();
    wanted.sort_unstable();
    eventually("picked objects", || {
        let refs = picked_refs(world)?;
        let bodies = live_bodies(world);
        let mut read: Vec<_> = refs.iter().map(|text| owner(&bodies, text)).collect();
        read.sort_unstable();
        read.dedup();
        let is_same = read
            .iter()
            .map(Option::as_deref)
            .eq(wanted.iter().copied().map(Some));
        let message = || format!("expected {wanted:?} picked, got {read:?} from {refs:?}");
        is_same.then_some(()).ok_or_else(message)
    });
}

/// Two or more edges are picked, and they are all edges of the feature `name`.
///
/// # Example
/// `assert_edges_picked(world, "Body1");`
pub(crate) fn assert_edges_picked(world: &BddWorld, name: &str) {
    let keys = feature_body(world, name).edge_keys.unwrap_or_default();
    eventually("picked edges", || {
        let refs = picked_refs(world)?;
        let is_edge = |text: &String| {
            let key = text.strip_prefix("edge:");
            key.is_some_and(|key| keys.iter().any(|edge| edge == key))
        };
        let message = || format!("expected two or more edges of {name:?} picked, got {refs:?}");
        let is_loop = refs.len() > 1 && refs.iter().all(is_edge);
        is_loop.then_some(()).ok_or_else(message)
    });
}

/// The one picked item is the edge of the feature `name` that goes through `at`.
///
/// # Example
/// `assert_only_edge(world, "Trim1", [8.0, 5.0, 0.0]);`
pub(crate) fn assert_only_edge(world: &BddWorld, name: &str, at: Point3) {
    let keys = feature_body(world, name).edge_keys.unwrap_or_default();
    let is_near =
        |index: &usize| nearest_on_edge(world, name, *index, &[at]).distances[0] < SAME_POINT_CM;
    let index = (0..keys.len()).find(is_near);
    let index = index.unwrap_or_else(|| panic!("{name:?}: expected an edge at {at:?} cm"));
    let wanted = [format!("edge:{}", keys[index])];
    eventually("picked edge", || {
        let refs = picked_refs(world)?;
        let message = || format!("expected {wanted:?} picked, got {refs:?}");
        (refs == wanted).then_some(()).ok_or_else(message)
    });
}

/// The view shows the colour of a picked item at `at`, or it does not.
///
/// # Example
/// `assert_drawn_picked(world, [8.0, 5.0, 0.0], true);`
pub(crate) fn assert_drawn_picked(world: &mut BddWorld, at: Point3, picked: bool) {
    let area = area_at(world, at);
    eventually("colour of a picked item", || {
        let colours = pictures_at(world, &[area], 8).remove(0);
        let message = || format!("{at:?} cm: expected picked = {picked}, got {colours:?}");
        let is_shown = colours.iter().any(|colour| is_picked_colour(*colour));
        (is_shown == picked).then_some(()).ok_or_else(message)
    });
}

fn is_picked_colour(colour: [u8; 3]) -> bool {
    PICKED_COLOURS.iter().any(|picked| {
        let mut parts = colour.into_iter().zip(*picked);
        parts.all(|(shown, wanted)| shown.abs_diff(wanted) < 12)
    })
}

/// The picked items are points of a curve or a surface: one at each place of `picked`, and none at
/// a place of `free`.
///
/// # Example
/// `assert_points_picked(world, &[[3.0, 2.0, 0.0]], &[[0.0; 3]]);`
pub(crate) fn assert_points_picked(world: &mut BddWorld, picked: &[Point3], free: &[Point3]) {
    let refs = picked_refs(world).expect("picked items");
    assert_eq!(refs.len(), picked.len(), "picked points, got {refs:?}");
    for at in picked {
        assert_drawn_picked(world, *at, true);
    }
    for at in free {
        assert_drawn_picked(world, *at, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(index: i64, name: &str, face: &str) -> BodyInfo {
        BodyInfo {
            index,
            feature_id: 7 + index as u64,
            feature_name: name.into(),
            key: format!("key-{name}"),
            face_keys: Some(vec![face.into()]),
            ..Default::default()
        }
    }

    #[test]
    fn a_picked_item_belongs_to_the_feature_of_its_body() {
        let bodies = [body(0, "A", "0a"), body(1, "B", "0b")];
        for (text, name) in [
            ("face:0b", "B"),
            ("body/0", "A"),
            ("feature:8", "B"),
            ("key-A", "A"),
        ] {
            assert_eq!(owner(&bodies, text).as_deref(), Some(name), "{text}");
        }
        assert_eq!(owner(&bodies, "face:0c"), None);
    }

    #[test]
    fn a_box_around_two_objects_has_both() {
        let boxes = [[[0.0; 3], [1.0; 3]], [[-2.0, 0.5, 0.0], [0.0, 3.0, 0.5]]];
        let wanted = [[-2.0, 0.0, 0.0], [1.0, 3.0, 1.0]];
        assert_eq!(common_box(boxes.into_iter()), wanted);
    }

    #[test]
    fn only_the_two_teal_colours_are_picked() {
        assert!(is_picked_colour([90, 230, 210]));
        assert!(!is_picked_colour([200, 200, 200]));
    }
}
