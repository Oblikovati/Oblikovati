// SPDX-License-Identifier: GPL-2.0-only
//! Edit CVs on a skin that follows the dimensions of its sketches (#4405).
//! `core_surfacing` uses the same model with the names of its scenario.

use crate::{
    steps::{
        advanced_surfacing::{
            audit::notes::{recall, remember},
            geometry_probe::{Point3, distance, feature_body, surface_at},
            shared::{add_named_feature, ensure_part_doc, list_model_features},
            surfaces_ext::surface_edit::body_cvs,
            tool_picks::{accept, begin, made, pick_at},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddConstraintArgs, AddDimensionArgs, AddSketchEntityArgs, CreateSketchArgs, DriveDimensionArgs,
};
use serde_json::json;

const SKIN: &str = "ParamSkin1";
const LINES: &str = "sculpted-skin-lines";
const UNSCULPTED: &str = "UnsculptedSkin";
/// Y in cm of the two lines of each sketch. Four lines give an inner row of control vertices.
const SKETCH_ROWS: [[f64; 2]; 2] = [[0.0, 2.0], [4.0, 6.0]];
/// Length in cm of each line of the sketches.
pub(crate) const LENGTH_CM: f64 = 6.0;
/// The new length in cm of the first line.
pub(crate) const LONGER_CM: f64 = LENGTH_CM + 3.0;
/// A place on the skin that is not on a line.
const ON_SKIN: Point3 = [3.0, 3.0, 0.0];
const STEP_CM: f64 = 0.2;
const SAME_CM: f64 = 1e-6; // tol:display

/// Draw a line along X with a fixed start and a dimension for its length.
fn add_line(world: &BddWorld, sketch: i64, y: f64) {
    let client = world.client().expect("wire client");
    let line = AddSketchEntityArgs {
        sketch_index: sketch,
        kind: "line".into(),
        points: Some(vec![Some(vec![0.0, y]), Some(vec![LENGTH_CM, y])]),
        ..Default::default()
    };
    let line = client.sketch().add_entity(&line).expect("sketch.addEntity");
    let ends = line.point_i_ds.expect("the ends of the line");
    let fixed = AddConstraintArgs {
        sketch_index: sketch,
        kind: "ground".into(),
        entities: Some(vec![ends[0]]),
        ..Default::default()
    };
    client
        .constrain()
        .add(&fixed)
        .expect("sketch.addConstraint");
    let length = AddDimensionArgs {
        sketch_index: sketch,
        kind: "distance".into(),
        entities: Some(ends),
        expression: format!("{LENGTH_CM} cm"),
        ..Default::default()
    };
    client
        .dimension()
        .add(&length)
        .expect("sketch.addDimension");
}

/// Add a sketch on the XY plane with a line at each Y of `rows` in cm. The result has the index of
/// the sketch and the number of each of its curves.
///
/// # Example
/// `let [first, second] = add_line_sketch(world, [0.0, 2.0]);`
pub(crate) fn add_line_sketch(world: &BddWorld, rows: [f64; 2]) -> [[f64; 2]; 2] {
    let client = world.client().expect("wire client");
    let plane = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane).expect("sketch.create");
    for y in rows {
        add_line(world, sketch.sketch_index, y);
    }
    [0.0, 1.0].map(|curve| [sketch.sketch_index as f64, curve])
}

fn add_skin(world: &mut BddWorld, name: &str) {
    let lines = recall(world, LINES);
    let line = |it: &[f64]| json!({ "sketchIndex": it[0] as i64, "entityId": it[1] as u64 });
    let lines: Vec<_> = lines.chunks(2).map(line).collect();
    let args = json!({
        "uCurveRefs": lines, "explicitControl": true, "degreeU": 3, "rebuildSpans": 1
    });
    add_named_feature(world, "networkSurface", args, name);
}

#[given("a Skin surface driven by two parametric 2D sketches")]
fn given_skin_of_two_sketches(world: &mut BddWorld) {
    add_sketched_skin(world, SKIN);
}

/// Add the skin `name` over the lines of two sketches with dimensions.
///
/// # Example
/// `add_sketched_skin(world, "Skin1");`
pub(crate) fn add_sketched_skin(world: &mut BddWorld, name: &str) {
    ensure_part_doc(world);
    let lines = SKETCH_ROWS.map(|rows| add_line_sketch(world, rows));
    remember(world, LINES, &lines.concat().concat());
    add_skin(world, name);
}

/// Move an inner CV of the skin 2 mm along its normal in the panel of the tool.
///
/// # Example
/// `move_inner_cv(world);`
#[when("I move an interior CV 2 mm along the surface normal using Edit CVs")]
pub(crate) fn move_inner_cv(world: &mut BddWorld) {
    begin(world, "Surface.CvSculpt");
    pick_at(world, "Target Surface", ON_SKIN);
    fill_field(world, "Control Vertex U", "1");
    fill_field(world, "Control Vertex V", "1");
    fill_field(world, "Along Normal", "2 mm");
    accept(world);
}

/// The skin stays in the model, and the sculpt is a feature of its own after it.
#[then("a non-destructive CV Sculpt feature is recorded in the Model Browser")]
fn then_sculpt_is_a_feature(world: &mut BddWorld) {
    let sculpt = made(world);
    expect::browser_rows(world, &[SKIN, &sculpt], true);
    add_unsculpted(world);
    assert_one_cv_moved(world, SKIN, LENGTH_CM);
}

/// Add the same skin again. `assert_one_cv_moved` compares the sculpt with it.
///
/// # Example
/// `add_unsculpted(world);`
pub(crate) fn add_unsculpted(world: &mut BddWorld) {
    add_skin(world, UNSCULPTED);
}

#[then(
    "modifying an upstream 2D sketch dimension rebuilds the Skin and reapplies the 2 mm CV Sculpt offset"
)]
fn then_sculpt_follows_sketch(world: &mut BddWorld) {
    lengthen_first_line(world);
    assert_one_cv_moved(world, SKIN, LONGER_CM);
}

/// Set the dimension of the first line of the first sketch to `LONGER_CM`.
///
/// # Example
/// `lengthen_first_line(world);`
pub(crate) fn lengthen_first_line(world: &mut BddWorld) {
    let change = DriveDimensionArgs {
        sketch_index: 0,
        dimension_index: 0,
        expression: format!("{LONGER_CM} cm"),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let changed = client.dimension().edit(&change);
    changed.unwrap_or_else(|cause| panic!("sketch.driveDimension({change:?}): {cause}"));
}

/// The sculpt is the feature after the skin.
fn sculpted_cvs(world: &BddWorld, skin: &str) -> Vec<Point3> {
    let features = list_model_features(world);
    let sculpt = features.iter().skip_while(|it| it.name != skin).nth(1);
    let sculpt =
        sculpt.unwrap_or_else(|| panic!("expected a sculpt after {skin:?} in {features:?}"));
    body_cvs(world, &feature_body(world, &sculpt.name)).0
}

/// The same skin without the sculpt has the same control vertices, and only one of them is not
/// 2 mm along the normal. The first line of the sketches has the length `length`.
///
/// # Example
/// `assert_one_cv_moved(world, "Skin1", LENGTH_CM);`
pub(crate) fn assert_one_cv_moved(world: &BddWorld, skin: &str, length: f64) {
    let (base, width) = body_cvs(world, &feature_body(world, UNSCULPTED));
    let first_line = base.iter().filter(|at| at[1].abs() <= SAME_CM);
    let reach = first_line.map(|at| at[0]).fold(0.0, f64::max);
    assert!(
        (reach - length).abs() <= SAME_CM,
        "expected a skin from a line of {length} cm, got {reach} cm"
    );
    let (_, normal) = surface_at(world, UNSCULPTED, [0.5, 0.5]);
    for (index, (from, to)) in base.iter().zip(sculpted_cvs(world, skin)).enumerate() {
        let step = if index == width + 1 { STEP_CM } else { 0.0 };
        let wanted = std::array::from_fn(|axis| from[axis] + step * normal[axis]);
        assert!(
            distance(wanted, to) <= SAME_CM,
            "control vertex {index}: expected {wanted:?} cm, got {to:?}"
        );
    }
}
