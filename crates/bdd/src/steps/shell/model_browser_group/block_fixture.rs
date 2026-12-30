// SPDX-License-Identifier: GPL-2.0-only
//! A block for the scenarios that start with an empty part (#4429).

use crate::mm_point;
use crate::world::BddWorld;
use oblikovati_api::{
    json::JsonValue,
    wire::{AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};

/// The corners of the rectangle in millimeters.
const CORNERS: [[f64; 2]; 4] = [[0., 0.], [40., 0.], [40., 20.], [0., 20.]];
/// The distance gets the name d0, and the taper gets the name d1.
const EXTRUSION: &str = r#"{"distance": "1 in", "taper": "0 deg", "sketchIndex": "#;

/// Make a rectangle without dimensions, and extrude it 1 in with zero taper.
pub(super) fn extrude_rectangle(world: &BddWorld) {
    let sketch_index = draw_rectangle(world);
    let args = JsonValue::parse(&format!("{EXTRUSION}{sketch_index}}}"));
    let extrusion = AddFeatureArgs {
        kind: "extrude".into(),
        args: args.expect("arguments of the extrusion"),
    };
    let client = world.client().expect("wire client");
    let added = client.features().add(&extrusion);
    added.expect("features.add(extrude)");
}

fn draw_rectangle(world: &BddWorld) -> i64 {
    let client = world.client().expect("wire client");
    let plane = CreateSketchArgs {
        plane: "xy".into(),
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane).expect("sketch.create(xy)");
    let sketch_index = sketch.sketch_index;
    for (index, start) in CORNERS.into_iter().enumerate() {
        let end = CORNERS[(index + 1) % CORNERS.len()];
        let line = AddSketchEntityArgs {
            sketch_index,
            kind: "line".into(),
            points: Some(vec![mm_point(start), mm_point(end)]),
            ..Default::default()
        };
        let added = client.sketch().add_entity(&line);
        added.expect("sketch.addEntity(line)");
    }
    sketch_index
}
