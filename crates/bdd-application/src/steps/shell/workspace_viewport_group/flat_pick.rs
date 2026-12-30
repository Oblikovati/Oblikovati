// SPDX-License-Identifier: GPL-2.0-only
//! Selection of the entities of an open 2D sketch with the keyboard and with a window (#4429).

use super::common::{ensure_live_part, set_view_orientation};
use crate::{
    mm_point,
    steps::{
        camera_view::ScreenCamera, shell::live_controls::eventually,
        sketch::assertions::sketch_entities,
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::FRONT_VIEW_ORIENTATION,
    wire::{AddSketchEntityArgs, CreateSketchArgs, SketchArgs},
};

/// A kind of entity, its points in millimeters, and its radius.
type Curve = (&'static str, &'static [[f64; 2]], &'static str);

/// The first two curves are left of the others, with free space between them.
const CURVES: [Curve; 5] = [
    ("line", &[[-25., -20.], [-10., -20.]], ""),
    ("circle", &[[-18., -8.]], "5 mm"),
    ("line", &[[10., -10.], [30., -10.]], ""),
    ("arc", &[[20., 0.], [28., 0.], [20., 8.]], "8 mm"),
    ("circle", &[[40., 5.]], "4 mm"),
];
/// Opposite corners of a window around the first two curves only. All of it is in the view: a
/// drag that starts on a docked panel does not go to the sketch.
const WINDOW: [[f64; 2]; 2] = [[-29., 3.], [-5., -27.]];
/// The curves of `WINDOW`.
const IN_WINDOW: [&str; 2] = ["line", "circle"];

/// Open a new sketch with lines, an arc, and circles, and look straight at it.
pub(super) fn open_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    let client = world.client().expect("wire client");
    let args = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch_index = client
        .sketch()
        .create(&args)
        .expect("sketch.create")
        .sketch_index;
    for curve in CURVES {
        add(world, sketch_index, curve);
    }
    let sketch = SketchArgs { sketch_index };
    client.sketch().edit(&sketch).expect("sketch.edit");
    world.sketch.active_sketch_index = Some(sketch_index);
    // The front view looks at the XY plane.
    set_view_orientation(world, FRONT_VIEW_ORIENTATION);
    crate::steps::shell::verify::selection_count(world, 0);
}

fn add(world: &BddWorld, sketch_index: i64, (kind, points, radius): Curve) {
    let args = AddSketchEntityArgs {
        sketch_index,
        kind: kind.into(),
        points: Some(points.iter().map(|it| mm_point(*it)).collect()),
        radius: radius.into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let added = client.sketch().add_entity(&args);
    added.unwrap_or_else(|cause| panic!("sketch.addEntity({kind}): {cause}"));
}

/// The number and the kind of each curve of the open sketch, without the points.
fn curves(world: &BddWorld) -> Vec<(u64, String)> {
    let entities = sketch_entities(world, open_index(world));
    let curves = entities.into_iter().filter(|it| it.kind != "point");
    curves.map(|it| (it.id, it.kind)).collect()
}

fn open_index(world: &BddWorld) -> i64 {
    let index = world.sketch.active_sketch_index;
    index.expect("a Given step opens the sketch")
}

/// Drag from the upper left to the lower right corner, thus only complete curves are chosen.
pub(super) fn drag_window(world: &mut BddWorld) {
    let window = world.window_bounds().expect("bounds of the window");
    let client = world.client().expect("wire client");
    let view = client.view();
    let camera = view.camera().expect("view.getCamera");
    let camera = ScreenCamera::new(&camera, window).expect("a camera");
    let [from, to] = WINDOW.map(|[x, y]| {
        // The wire tells places in centimeters.
        let pixel = camera.pixel([x / 10., y / 10., 0.]);
        let pixel = pixel.unwrap_or_else(|| panic!("[{x}, {y}] mm: expected it in the view"));
        pixel.map(|value| value.round() as i16)
    });
    world.drag_between(from, to, 8).expect("drag a window");
}

/// All curves are selected, and the status tells how many entities the selection has.
pub(super) fn expect_all_selected(world: &BddWorld) {
    let wanted: Vec<u64> = curves(world).into_iter().map(|it| it.0).collect();
    assert_eq!(wanted.len(), CURVES.len(), "curves of the open sketch");
    let count = eventually("selection of the complete sketch", || {
        let selected = selected(world)?;
        let has_all = wanted.iter().all(|it| selected.contains(it));
        let message = || format!("expected the entities {wanted:?}, got {selected:?}");
        has_all.then_some(selected.len()).ok_or_else(message)
    });
    crate::steps::expect::status(world, &[&count.to_string(), "selected"]);
}

/// Of the curves, only those of the window are selected.
pub(super) fn expect_window_selected(world: &BddWorld) {
    let all = curves(world);
    let wanted: Vec<u64> = all.iter().take(IN_WINDOW.len()).map(|it| it.0).collect();
    let kinds = all.iter().take(IN_WINDOW.len()).map(|it| it.1.as_str());
    assert!(kinds.eq(IN_WINDOW), "curves of the window: got {all:?}");
    eventually("selection of the window", || {
        let mut chosen = selected(world)?;
        chosen.retain(|id| all.iter().any(|it| it.0 == *id));
        chosen.sort_unstable();
        let message = || format!("expected the curves {wanted:?} of {all:?}, got {chosen:?}");
        (chosen == wanted).then_some(()).ok_or_else(message)
    });
}

pub(super) fn expect_no_curves(world: &BddWorld) {
    eventually("empty sketch", || {
        let left = curves(world);
        let message = || format!("expected no curves in the sketch, got {left:?}");
        left.is_empty().then_some(()).ok_or_else(message)
    });
}

fn selected(world: &BddWorld) -> Result<Vec<u64>, String> {
    let client = world.client()?;
    let reply = client.model().selection();
    let reply = reply.map_err(|cause| format!("model.selection: {cause}"))?;
    let refs = reply.refs.unwrap_or_default();
    refs.iter().map(|it| entity_number(it)).collect()
}

/// A selected entity has the form `sketch:<sketch>/entity/<number>`.
fn entity_number(reference: &str) -> Result<u64, String> {
    let number = reference.rsplit_once("/entity/").map(|it| it.1.parse());
    let message = || format!("expected sketch:<sketch>/entity/<number>, got {reference:?}");
    number.and_then(Result::ok).ok_or_else(message)
}

#[cfg(test)]
mod tests {
    use super::entity_number;

    #[test]
    fn a_reference_to_an_entity_has_its_number_at_the_end() {
        assert_eq!(entity_number("sketch:3/entity/17"), Ok(17));
        for other in ["face:1", "sketch:3/entity/x", ""] {
            assert!(entity_number(other).unwrap_err().contains(other));
        }
    }
}
